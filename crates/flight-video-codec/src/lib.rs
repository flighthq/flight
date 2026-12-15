#![doc = include_str!("../README.md")]

mod annexb;
mod types;
mod video_stream;

pub mod contract;

pub use contract::AnnexBConfig;
pub use contract::AnnexBLengthPrefixedConfig;
pub use contract::DecodedVideo;
pub use contract::DecodedVideoFrame;
pub use contract::EncodedVideoPacket;
pub use contract::HostVideoDecodeCapabilities;
pub use contract::HostVideoDecodeFormatCapability;
pub use contract::HostVideoStreamCapability;
pub use contract::TimedVideoFrame;
pub use contract::VIDEO_CODEC_AV1;
pub use contract::VIDEO_CODEC_VP8;
pub use contract::VIDEO_CODEC_VP9;
pub use contract::VideoChromaSubsampling;
pub use contract::VideoCodecRegistry;
pub use contract::VideoColorMatrix;
pub use contract::VideoColorRange;
pub use contract::VideoDecodeFuture;
pub use contract::VideoDemuxer;
pub use contract::VideoDemuxerFactory;
pub use contract::VideoPacketDecoder;
pub use contract::VideoPacketDecoderFactory;
pub use contract::VideoPicture;
pub use contract::VideoStream;
pub use contract::VideoStreamCodecRegistration;
pub use contract::VideoStreamFailure;
pub use contract::VideoStreamFailureReason;
pub use contract::VideoStreamLimits;
pub use contract::VideoTrackInfo;
pub use contract::append_annexb_packet;
pub use contract::convert_video_picture_to_timed_frame;
pub use contract::create_video_codec_registry;
pub use contract::create_video_stream_failure;
pub use contract::create_video_stream_limits;
pub use contract::get_video_picture_plane_lengths;
pub use contract::get_video_stream_track;
pub use contract::open_video_stream;
pub use contract::parse_annexb_config;
pub use contract::read_video_stream_frame;
pub use contract::read_video_stream_picture;
pub use contract::register_video_demuxer;
pub use contract::register_video_packet_decoder;
