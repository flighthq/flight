//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) native decoder binding: the plain-data failure names which MediaCodec step refused

use std::collections::{HashMap, VecDeque};
use std::ffi::{CStr, c_void};
use std::sync::Arc;

use flight_video_codec::{
    AnnexBConfig, AnnexBLengthPrefixedConfig, EncodedVideoPacket, VideoChromaSubsampling,
    VideoCodecRegistry, VideoColorMatrix, VideoColorRange, VideoPacketDecoder, VideoPicture,
    VideoStreamCodecRegistration, VideoStreamFailure, VideoStreamFailureReason, VideoStreamLimits,
    VideoTrackInfo, append_annexb_packet, create_video_stream_failure, parse_annexb_config,
    register_video_packet_decoder,
};

use crate::mediacodec_api::{
    MEDIA_STATUS_OK, MEDIACODEC_BUFFER_FLAG_CODEC_CONFIG, MEDIACODEC_BUFFER_FLAG_END_OF_STREAM,
    MEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED, MEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED,
    MEDIACODEC_INFO_TRY_AGAIN_LATER, MediaCodecApi, MediaCodecBufferInfo,
};

struct MediaCodecPacketDecoder {
    api: MediaCodecApi,
    codec: *mut c_void,
    config: AnnexBConfig,
    drained: bool,
    durations: HashMap<i64, Option<u64>>,
    finished: bool,
    layout: Option<MediaCodecOutputLayout>,
    limits: VideoStreamLimits,
    pending: VecDeque<VideoPicture>,
    sent_parameter_sets: bool,
    started: bool,
}

// The decoded-buffer layout the codec last announced: the full buffer's stride and slice height,
// the visible crop inside it, the colour format and the signalled colour description.
#[derive(Clone, Copy)]
struct MediaCodecOutputLayout {
    color_format: i32,
    color_matrix: VideoColorMatrix,
    color_range: VideoColorRange,
    crop_left: usize,
    crop_top: usize,
    height: usize,
    slice_height: usize,
    stride: usize,
    width: usize,
}

fn create_mediacodec_packet_decoder(
    api: &MediaCodecApi,
    mime_type: &CStr,
    track: &VideoTrackInfo,
    limits: &VideoStreamLimits,
) -> Result<MediaCodecPacketDecoder, VideoStreamFailure> {
    let config = parse_annexb_config(&track.codec, &track.codec_private)?;
    let width = i32::try_from(track.width).map_err(|_| too_large())?;
    let height = i32::try_from(track.height).map_err(|_| too_large())?;
    // SAFETY: the MIME type is a C string; a returned codec is owned by the decoder below.
    let codec = unsafe { (api.codec_create_decoder_by_type)(mime_type.as_ptr()) };
    if codec.is_null() {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedCodec,
            "this device has no MediaCodec decoder for the track's codec",
        ));
    }
    let mut decoder = MediaCodecPacketDecoder {
        api: *api,
        codec,
        config,
        drained: false,
        durations: HashMap::new(),
        finished: false,
        layout: None,
        limits: limits.clone(),
        pending: VecDeque::new(),
        sent_parameter_sets: false,
        started: false,
    };
    // SAFETY: the format is created, filled with C-string keys, used to configure and deleted.
    let status = unsafe {
        let format = (api.format_new)();
        if format.is_null() {
            return Err(failed("MediaCodec could not allocate a media format"));
        }
        (api.format_set_string)(format, c"mime".as_ptr(), mime_type.as_ptr());
        (api.format_set_int32)(format, c"width".as_ptr(), width);
        (api.format_set_int32)(format, c"height".as_ptr(), height);
        let status =
            (api.codec_configure)(codec, format, std::ptr::null_mut(), std::ptr::null_mut(), 0);
        (api.format_delete)(format);
        status
    };
    if status != MEDIA_STATUS_OK {
        return Err(failed("MediaCodec refused the track's configuration"));
    }
    // SAFETY: the codec is configured.
    if unsafe { (api.codec_start)(codec) } != MEDIA_STATUS_OK {
        return Err(failed("MediaCodec would not start"));
    }
    decoder.started = true;
    return Ok(decoder);
}

/// Loads MediaCodec and returns a registration that adds its `avc1` and `hvc1` decoders
/// (`register_mediacodec_video_packet_decoders`) to a playback owner's stream registry, such as
/// `create_gl_video_host_with_stream_codecs` takes. `None` off Android; `explain_mediacodec_api` says
/// why.
pub fn create_mediacodec_video_stream_codec_registration() -> Option<VideoStreamCodecRegistration> {
    let api = crate::mediacodec_api::load_mediacodec_api()?;
    return Some(Arc::new(move |registry| {
        register_mediacodec_video_packet_decoders(&api, registry);
    }));
}

fn close_mediacodec_packet_decoder(decoder: &mut MediaCodecPacketDecoder) {
    if decoder.codec.is_null() {
        return;
    }
    // SAFETY: the codec was created by this decoder and is stopped and deleted exactly once.
    unsafe {
        if decoder.started {
            (decoder.api.codec_stop)(decoder.codec);
        }
        (decoder.api.codec_delete)(decoder.codec);
    }
    decoder.codec = std::ptr::null_mut();
}

// Copies the visible region of one decoded buffer into I420 planes.
fn copy_mediacodec_picture(
    layout: &MediaCodecOutputLayout,
    data: &[u8],
    timestamp_us: i64,
    duration_us: Option<u64>,
) -> Result<VideoPicture, VideoStreamFailure> {
    let malformed = || {
        return create_video_stream_failure(
            VideoStreamFailureReason::DecoderFailed,
            "a MediaCodec output buffer is smaller than its announced layout",
        );
    };
    let (width, height) = (layout.width, layout.height);
    let chroma_width = width.div_ceil(2);
    let chroma_height = height.div_ceil(2);
    let luma_plane = layout
        .stride
        .checked_mul(layout.slice_height)
        .ok_or_else(malformed)?;
    let mut y = Vec::with_capacity(width * height);
    for row in 0..height {
        let start = (layout.crop_top + row) * layout.stride + layout.crop_left;
        y.extend_from_slice(data.get(start..start + width).ok_or_else(malformed)?);
    }
    let mut u = Vec::with_capacity(chroma_width * chroma_height);
    let mut v = Vec::with_capacity(chroma_width * chroma_height);
    let chroma_top = layout.crop_top / 2;
    let chroma_left = layout.crop_left / 2;
    if layout.color_format == MEDIACODEC_COLOR_FORMAT_YUV420_PLANAR {
        // Planar: a quarter-size U plane then a quarter-size V plane, each at half the stride.
        let chroma_stride = layout.stride.div_ceil(2);
        let chroma_plane = chroma_stride * layout.slice_height.div_ceil(2);
        for row in 0..chroma_height {
            let start = luma_plane + (chroma_top + row) * chroma_stride + chroma_left;
            u.extend_from_slice(
                data.get(start..start + chroma_width)
                    .ok_or_else(malformed)?,
            );
            let start = start + chroma_plane;
            v.extend_from_slice(
                data.get(start..start + chroma_width)
                    .ok_or_else(malformed)?,
            );
        }
    } else {
        // Semi-planar: one plane of interleaved U, V pairs at the full stride.
        for row in 0..chroma_height {
            let start = luma_plane + (chroma_top + row) * layout.stride + chroma_left * 2;
            let pairs = data
                .get(start..start + chroma_width * 2)
                .ok_or_else(malformed)?;
            for [cb, cr] in pairs.as_chunks::<2>().0 {
                u.push(*cb);
                v.push(*cr);
            }
        }
    }
    return Ok(VideoPicture {
        chroma: VideoChromaSubsampling::Yuv420,
        color_matrix: layout.color_matrix,
        color_range: layout.color_range,
        duration_us,
        height,
        timestamp_us,
        u: u.into_boxed_slice(),
        v: v.into_boxed_slice(),
        width,
        y: y.into_boxed_slice(),
    });
}

fn failed(message: &'static str) -> VideoStreamFailure {
    return create_video_stream_failure(VideoStreamFailureReason::DecoderFailed, message);
}

fn finish_mediacodec_video_packets(
    decoder: &mut MediaCodecPacketDecoder,
) -> Result<(), VideoStreamFailure> {
    if !decoder.finished {
        queue_mediacodec_input(decoder, &[], 0, MEDIACODEC_BUFFER_FLAG_END_OF_STREAM)?;
        decoder.finished = true;
    }
    return Ok(());
}

// Waits up to `timeout_us` for one output event and handles it: a format change updates the
// layout, a buffer becomes a pending picture, and the end-of-stream flag marks the codec drained.
// `false` when the codec had nothing to report in time.
fn pull_mediacodec_output(
    decoder: &mut MediaCodecPacketDecoder,
    timeout_us: i64,
) -> Result<bool, VideoStreamFailure> {
    let api = decoder.api;
    let mut info = MediaCodecBufferInfo::default();
    // SAFETY: the codec is live and `info` is a valid buffer-info out parameter.
    let index = unsafe { (api.codec_dequeue_output_buffer)(decoder.codec, &mut info, timeout_us) };
    if index == MEDIACODEC_INFO_TRY_AGAIN_LATER {
        return Ok(false);
    }
    if index == MEDIACODEC_INFO_OUTPUT_FORMAT_CHANGED {
        // SAFETY: the returned format is owned by this call and deleted after it is read.
        let format = unsafe { (api.codec_get_output_format)(decoder.codec) };
        if format.is_null() {
            return Err(failed(
                "MediaCodec announced a format change without a format",
            ));
        }
        let layout = read_mediacodec_output_layout(&api, format, &decoder.limits);
        // SAFETY: the format was returned owned above.
        unsafe { (api.format_delete)(format) };
        decoder.layout = Some(layout?);
        return Ok(true);
    }
    if index == MEDIACODEC_INFO_OUTPUT_BUFFERS_CHANGED {
        return Ok(true);
    }
    let Ok(index) = usize::try_from(index) else {
        return Err(failed("MediaCodec failed while decoding"));
    };
    let picture = read_mediacodec_output_buffer(decoder, index, &info);
    // SAFETY: the buffer index was dequeued above and is returned exactly once, unrendered.
    unsafe { (api.codec_release_output_buffer)(decoder.codec, index, false) };
    if info.flags & MEDIACODEC_BUFFER_FLAG_END_OF_STREAM != 0 {
        decoder.drained = true;
    }
    if let Some(picture) = picture? {
        if decoder.pending.len() >= decoder.limits.max_pending_pictures {
            return Err(create_video_stream_failure(
                VideoStreamFailureReason::ResourceLimitExceeded,
                "the decoder holds more pictures than the stream's pending limit",
            ));
        }
        decoder.pending.push_back(picture);
    }
    return Ok(true);
}

// Hands `bytes` to the codec in one input buffer, reading output while every input buffer is busy.
fn queue_mediacodec_input(
    decoder: &mut MediaCodecPacketDecoder,
    bytes: &[u8],
    timestamp_us: i64,
    flags: u32,
) -> Result<(), VideoStreamFailure> {
    let api = decoder.api;
    let mut waited_us = 0;
    let index = loop {
        // SAFETY: the codec is live.
        let index =
            unsafe { (api.codec_dequeue_input_buffer)(decoder.codec, MEDIACODEC_POLL_TIMEOUT_US) };
        if let Ok(index) = usize::try_from(index) {
            break index;
        }
        if index != MEDIACODEC_INFO_TRY_AGAIN_LATER {
            return Err(failed("MediaCodec failed while accepting input"));
        }
        pull_mediacodec_output(decoder, 0)?;
        waited_us += MEDIACODEC_POLL_TIMEOUT_US;
        if waited_us >= MEDIACODEC_STALL_TIMEOUT_US {
            return Err(failed("MediaCodec stopped accepting input"));
        }
    };
    let mut capacity = 0;
    // SAFETY: the index was dequeued above; the buffer holds `capacity` writable bytes until queued.
    let buffer = unsafe { (api.codec_get_input_buffer)(decoder.codec, index, &mut capacity) };
    if buffer.is_null() || capacity < bytes.len() {
        // Return the buffer empty so the codec does not lose it, then refuse the packet.
        // SAFETY: the index is still owned by this call.
        unsafe { (api.codec_queue_input_buffer)(decoder.codec, index, 0, 0, 0, 0) };
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::ResourceLimitExceeded,
            "a packet is larger than MediaCodec's input buffer",
        ));
    }
    // SAFETY: `buffer` has at least `bytes.len()` writable bytes, checked above.
    let status = unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), buffer, bytes.len());
        // Times travel as the codec's u64 and come back unchanged, so a negative time survives.
        (api.codec_queue_input_buffer)(
            decoder.codec,
            index,
            0,
            bytes.len(),
            timestamp_us as u64,
            flags,
        )
    };
    if status != MEDIA_STATUS_OK {
        return Err(failed("MediaCodec refused an input buffer"));
    }
    return Ok(());
}

fn read_mediacodec_output_buffer(
    decoder: &mut MediaCodecPacketDecoder,
    index: usize,
    info: &MediaCodecBufferInfo,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    if info.size <= 0 {
        return Ok(None);
    }
    let Some(layout) = decoder.layout else {
        return Err(failed(
            "MediaCodec returned a picture before its output format",
        ));
    };
    let mut capacity = 0;
    // SAFETY: the index was dequeued by the caller; the buffer stays readable until released.
    let buffer =
        unsafe { (decoder.api.codec_get_output_buffer)(decoder.codec, index, &mut capacity) };
    let offset = usize::try_from(info.offset).map_err(|_| failed("bad output offset"))?;
    let size = info.size as usize;
    if buffer.is_null() || offset.checked_add(size).is_none_or(|end| end > capacity) {
        return Err(failed(
            "MediaCodec returned an output buffer outside its storage",
        ));
    }
    // SAFETY: `offset + size` lies inside the `capacity` bytes the codec lent, checked above.
    let data = unsafe { std::slice::from_raw_parts(buffer.add(offset), size) };
    let timestamp_us = info.presentation_time_us;
    let duration_us = decoder.durations.remove(&timestamp_us).flatten();
    return copy_mediacodec_picture(&layout, data, timestamp_us, duration_us).map(Some);
}

// Reads one announced output format into a layout. Width and height are the visible crop when the
// codec reports one; stride and slice height default to the buffer's width and height.
fn read_mediacodec_output_layout(
    api: &MediaCodecApi,
    format: *mut c_void,
    limits: &VideoStreamLimits,
) -> Result<MediaCodecOutputLayout, VideoStreamFailure> {
    let read = |key: &CStr| {
        let mut value = 0;
        // SAFETY: the format is live and the key a C string.
        return unsafe { (api.format_get_int32)(format, key.as_ptr(), &mut value) }
            .then_some(value);
    };
    let to_size = |value: i32| return usize::try_from(value).ok().filter(|value| *value > 0);
    let buffer_width = read(c"width")
        .and_then(to_size)
        .ok_or_else(|| failed("MediaCodec announced an output format without a width"))?;
    let buffer_height = read(c"height")
        .and_then(to_size)
        .ok_or_else(|| failed("MediaCodec announced an output format without a height"))?;
    let color_format = read(c"color-format")
        .ok_or_else(|| failed("MediaCodec announced an output format without a colour format"))?;
    if color_format != MEDIACODEC_COLOR_FORMAT_YUV420_PLANAR
        && color_format != MEDIACODEC_COLOR_FORMAT_YUV420_SEMI_PLANAR
    {
        return Err(create_video_stream_failure(
            VideoStreamFailureReason::UnsupportedPixelFormat,
            "MediaCodec decodes to a colour format other than planar or semi-planar YUV 4:2:0",
        ));
    }
    let stride = read(c"stride")
        .and_then(to_size)
        .unwrap_or(buffer_width)
        .max(buffer_width);
    let slice_height = read(c"slice-height")
        .and_then(to_size)
        .unwrap_or(buffer_height)
        .max(buffer_height);
    let crop = (
        read(c"crop-left"),
        read(c"crop-top"),
        read(c"crop-right"),
        read(c"crop-bottom"),
    );
    let (crop_left, crop_top, width, height) = match crop {
        (Some(left), Some(top), Some(right), Some(bottom))
            if 0 <= left && left <= right && 0 <= top && top <= bottom =>
        {
            (
                left as usize,
                top as usize,
                (right - left) as usize + 1,
                (bottom - top) as usize + 1,
            )
        }
        _ => (0, 0, buffer_width, buffer_height),
    };
    if crop_left + width > stride || crop_top + height > slice_height {
        return Err(failed("MediaCodec announced a crop outside its buffer"));
    }
    if width > limits.max_width || height > limits.max_height {
        return Err(too_large());
    }
    // color-standard 1 is BT.709; color-range 1 is full range (the MediaFormat constants).
    let color_matrix = if read(c"color-standard") == Some(1) {
        VideoColorMatrix::Bt709
    } else {
        VideoColorMatrix::Bt601
    };
    let color_range = if read(c"color-range") == Some(1) {
        VideoColorRange::Full
    } else {
        VideoColorRange::Limited
    };
    return Ok(MediaCodecOutputLayout {
        color_format,
        color_matrix,
        color_range,
        crop_left,
        crop_top,
        height,
        slice_height,
        stride,
        width,
    });
}

// While packets still arrive a picture is taken only if one is ready; once the stream is finished
// each remaining picture is waited for until the codec reports the end of the stream.
fn receive_mediacodec_video_picture(
    decoder: &mut MediaCodecPacketDecoder,
) -> Result<Option<VideoPicture>, VideoStreamFailure> {
    if decoder.pending.is_empty() && !decoder.drained {
        if decoder.finished {
            let mut waited_us = 0;
            while decoder.pending.is_empty() && !decoder.drained {
                if !pull_mediacodec_output(decoder, MEDIACODEC_POLL_TIMEOUT_US)? {
                    waited_us += MEDIACODEC_POLL_TIMEOUT_US;
                    if waited_us >= MEDIACODEC_STALL_TIMEOUT_US {
                        return Err(failed("MediaCodec stopped producing pictures"));
                    }
                }
            }
        } else {
            while decoder.pending.is_empty() && pull_mediacodec_output(decoder, 0)? {}
        }
    }
    return Ok(decoder.pending.pop_front());
}

/// Registers decoders for `avc1` (H.264) and `hvc1` (H.265) that hand Annex B access units to an
/// NDK MediaCodec decoder of the device's choosing and read 8-bit I420 pictures back in
/// presentation order. A device without a decoder for the codec fails the stream as
/// `UnsupportedCodec`; one that decodes only to a vendor layout fails it as
/// `UnsupportedPixelFormat`.
pub fn register_mediacodec_video_packet_decoders(
    api: &MediaCodecApi,
    registry: &mut VideoCodecRegistry,
) {
    for (codec, mime_type) in [("avc1", c"video/avc"), ("hvc1", c"video/hevc")] {
        let api = *api;
        register_video_packet_decoder(
            registry,
            codec,
            Arc::new(move |track, limits| {
                return create_mediacodec_packet_decoder(&api, mime_type, track, limits)
                    .map(|decoder| Box::new(decoder) as Box<dyn VideoPacketDecoder>);
            }),
        );
    }
}

fn send_mediacodec_video_packet(
    decoder: &mut MediaCodecPacketDecoder,
    packet: EncodedVideoPacket,
) -> Result<(), VideoStreamFailure> {
    if !decoder.sent_parameter_sets {
        decoder.sent_parameter_sets = true;
        if let AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig { parameter_sets, .. }) =
            &decoder.config
            && !parameter_sets.is_empty()
        {
            let parameter_sets = parameter_sets.clone();
            queue_mediacodec_input(
                decoder,
                &parameter_sets,
                0,
                MEDIACODEC_BUFFER_FLAG_CODEC_CONFIG,
            )?;
        }
    }
    let mut bytes = Vec::with_capacity(packet.data.len() + 16);
    append_annexb_packet(&decoder.config, &packet.data, &mut bytes)?;
    decoder
        .durations
        .insert(packet.timestamp_us, packet.duration_us);
    return queue_mediacodec_input(decoder, &bytes, packet.timestamp_us, 0);
}

fn too_large() -> VideoStreamFailure {
    return create_video_stream_failure(
        VideoStreamFailureReason::ResourceLimitExceeded,
        "the picture is larger than the stream's dimension limits",
    );
}

// SAFETY: the codec handle is used only through `&mut self`, and the NDK permits a codec to be
// driven from any one thread at a time.
unsafe impl Send for MediaCodecPacketDecoder {}

impl Drop for MediaCodecPacketDecoder {
    fn drop(&mut self) {
        return close_mediacodec_packet_decoder(self);
    }
}

impl VideoPacketDecoder for MediaCodecPacketDecoder {
    fn finish_video_packets(&mut self) -> Result<(), VideoStreamFailure> {
        return finish_mediacodec_video_packets(self);
    }

    fn receive_video_picture(&mut self) -> Result<Option<VideoPicture>, VideoStreamFailure> {
        return receive_mediacodec_video_picture(self);
    }

    fn send_video_packet(&mut self, packet: EncodedVideoPacket) -> Result<(), VideoStreamFailure> {
        return send_mediacodec_video_packet(self, packet);
    }
}

// The two YUV 4:2:0 layouts the MediaCodecInfo.CodecCapabilities constants define for ByteBuffer
// output.
const MEDIACODEC_COLOR_FORMAT_YUV420_PLANAR: i32 = 19;
const MEDIACODEC_COLOR_FORMAT_YUV420_SEMI_PLANAR: i32 = 21;
// How long one dequeue waits, and how long the decoder waits in total before treating a codec that
// accepts no input or produces no output as stalled.
const MEDIACODEC_POLL_TIMEOUT_US: i64 = 10_000;
const MEDIACODEC_STALL_TIMEOUT_US: i64 = 10_000_000;
