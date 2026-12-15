//! flight-compiler: rust-only

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

use flight_host::ProviderRef;
use flight_stream::AbortSignal;

/// One decoded straight-alpha RGBA8 video frame in row-major order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedVideoFrame {
    pub data: Box<[u8]>,
}

/// Fixed decoded video metadata and frames. `frame_rate_num / frame_rate_den` is frames per second;
/// every frame has exactly `width * height * 4` bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecodedVideo {
    pub frame_rate_den: u32,
    pub frame_rate_num: u32,
    pub frames: Box<[DecodedVideoFrame]>,
    pub height: usize,
    pub width: usize,
}

/// Boxed, Send future returned by a video decode capability.
pub type VideoDecodeFuture = Pin<Box<dyn Future<Output = Option<DecodedVideo>> + Send>>;

/// One native video format decode slot. Inputs are owned so the returned future is `'static`.
#[derive(Clone)]
pub struct HostVideoDecodeFormatCapability {
    pub decode: Arc<dyn Fn(Vec<u8>, AbortSignal) -> VideoDecodeFuture + Send + Sync>,
    pub provider: ProviderRef,
}

/// Native video decode capabilities. `y4m` is the whole-file fixed-rate slot; `streams` is the open
/// registry of timed, bounded container demuxers and packet decoders. Either may be absent.
#[derive(Clone, Default)]
pub struct HostVideoDecodeCapabilities {
    pub streams: Option<HostVideoStreamCapability>,
    pub y4m: Option<HostVideoDecodeFormatCapability>,
}

/// A provider's timed stream registry, shared by reference so retained capabilities stay cheap.
#[derive(Clone)]
pub struct HostVideoStreamCapability {
    pub provider: ProviderRef,
    pub registry: Arc<VideoCodecRegistry>,
}

/// One compressed access unit in presentation-ordered container time. Times are microseconds from
/// the container's zero; `duration_us` is `None` when the container does not state it.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: microsecond times stay exact in a TS number to ±2^53 µs (about 285 years)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EncodedVideoPacket {
    pub data: Box<[u8]>,
    pub duration_us: Option<u64>,
    pub is_keyframe: bool,
    pub timestamp_us: i64,
}

/// One decoded straight-alpha RGBA8 frame with its presentation time in microseconds. `data` holds
/// exactly `width * height * 4` bytes in row-major order.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: microsecond times stay exact in a TS number to ±2^53 µs (about 285 years)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimedVideoFrame {
    pub data: Box<[u8]>,
    pub duration_us: Option<u64>,
    pub height: usize,
    pub timestamp_us: i64,
    pub width: usize,
}

/// How the chroma planes of a `VideoPicture` are subsampled. `Yuv400` has no chroma planes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoChromaSubsampling {
    Yuv400 = 0,
    Yuv420 = 1,
    Yuv422 = 2,
    Yuv444 = 3,
}

/// The YCbCr-to-RGB matrix a picture was encoded with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoColorMatrix {
    Bt601 = 0,
    Bt709 = 1,
}

/// Whether luma spans 16..=235 (`Limited`) or 0..=255 (`Full`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoColorRange {
    Limited = 0,
    Full = 1,
}

/// Lookup-only registries, never iterated: demuxers keyed by lower-case MIME essence
/// (`video/webm`) and packet decoders keyed by codec identifier (`av01`, `vp08`, `vp09`). Callers
/// register their own vendor entries beside the provider's.
#[derive(Clone, Default)]
pub struct VideoCodecRegistry {
    pub decoders: HashMap<String, VideoPacketDecoderFactory>,
    pub demuxers: HashMap<String, VideoDemuxerFactory>,
}

/// Turns whole encoded container bytes into one video track's packets.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: the plain-data failure is the expected-miss sentinel that names which bound or check refused
pub type VideoDemuxerFactory = Arc<
    dyn Fn(Arc<[u8]>, &VideoStreamLimits) -> Result<Box<dyn VideoDemuxer>, VideoStreamFailure>
        + Send
        + Sync,
>;

/// Creates a packet decoder for one track, or fails when the track's codec setup is unsupported.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: the plain-data failure is the expected-miss sentinel that names which bound or check refused
pub type VideoPacketDecoderFactory = Arc<
    dyn Fn(
            &VideoTrackInfo,
            &VideoStreamLimits,
        ) -> Result<Box<dyn VideoPacketDecoder>, VideoStreamFailure>
        + Send
        + Sync,
>;

/// A container reader positioned on its first video track. `read_video_packet` returns `Ok(None)`
/// once the track is exhausted and keeps returning it.
pub trait VideoDemuxer: Send {
    fn get_video_track(&self) -> &VideoTrackInfo;
    fn read_video_packet(&mut self) -> Result<Option<EncodedVideoPacket>, VideoStreamFailure>;
}

/// A streaming packet-in, picture-out decoder. A decoder holds at most the stream limit's
/// `max_pending_pictures` decoded pictures; `finish_video_packets` drains the reorder delay after
/// the last packet.
pub trait VideoPacketDecoder: Send {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure>;
    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure>;
    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure>;
}

/// One decoded 8-bit YCbCr picture with tightly packed planes: `y` is `width * height` bytes and
/// each chroma plane is `chroma_width * chroma_height` bytes, where a subsampled axis rounds up.
// flight-lint: allow(contract-vocabulary) rust-only stream contract: microsecond times stay exact in a TS number to ±2^53 µs (about 285 years)
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoPicture {
    pub chroma: VideoChromaSubsampling,
    pub color_matrix: VideoColorMatrix,
    pub color_range: VideoColorRange,
    pub duration_us: Option<u64>,
    pub height: usize,
    pub timestamp_us: i64,
    pub u: Box<[u8]>,
    pub v: Box<[u8]>,
    pub width: usize,
    pub y: Box<[u8]>,
}

/// An open demux-and-decode pipeline over one track. Plain host data, read with
/// `read_video_stream_picture` or `read_video_stream_frame`; decoded storage is bounded by the
/// limits it was opened with.
pub struct VideoStream {
    pub(crate) decoder: Box<dyn VideoPacketDecoder>,
    pub(crate) demuxer: Box<dyn VideoDemuxer>,
    pub(crate) finished: bool,
    pub(crate) limits: VideoStreamLimits,
    pub(crate) pictures_read: usize,
    pub(crate) track: VideoTrackInfo,
}

/// Why opening or reading a stream failed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoStreamFailureReason {
    Aborted = 1,
    EmptyInput = 2,
    InputTooLarge = 3,
    UnsupportedContainer = 4,
    NoVideoTrack = 5,
    UnsupportedCodec = 6,
    MalformedInput = 7,
    TruncatedInput = 8,
    UnsupportedPixelFormat = 9,
    ResourceLimitExceeded = 10,
    DecoderFailed = 11,
}

/// Plain-data failure. `message` names the failing check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoStreamFailure {
    pub message: &'static str,
    pub reason: VideoStreamFailureReason,
}

/// Limits checked before encoded bytes are read or decoded storage is allocated. Every field must
/// be at least 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoStreamLimits {
    pub max_encoded_bytes: usize,
    pub max_height: usize,
    pub max_packet_bytes: usize,
    pub max_pending_pictures: usize,
    pub max_pictures: usize,
    pub max_width: usize,
}

/// The video track a demuxer selected. `codec` is the registry key; `codec_private` carries the
/// container's decoder setup bytes (empty when there are none). Sizes are the container's coded
/// size and may be zero when the container does not state them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoTrackInfo {
    pub codec: String,
    pub codec_private: Box<[u8]>,
    pub height: usize,
    pub width: usize,
}

/// One provider's additions to a stream registry, such as an installed platform decoder for `avc1`
/// or `hvc1`: a value a playback owner runs once against its registry when it is created. It is
/// shareable and opaque, so a provider can hand it to an owner it does not depend on.
pub type VideoStreamCodecRegistration = Arc<dyn Fn(&mut VideoCodecRegistry) + Send + Sync>;

/// Registry key for AV1 packet decoders.
pub const VIDEO_CODEC_AV1: &str = "av01";
/// Registry key for VP8 packet decoders.
pub const VIDEO_CODEC_VP8: &str = "vp08";
/// Registry key for VP9 packet decoders.
pub const VIDEO_CODEC_VP9: &str = "vp09";
