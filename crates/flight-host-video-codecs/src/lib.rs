#![doc = include_str!("../README.md")]

#[cfg(all(feature = "av1", not(target_arch = "wasm32")))]
mod av1_packet_decoder;
mod decoded_video;
mod ivf_demuxer;
#[cfg(feature = "mp4")]
mod mp4_demuxer;
#[cfg(feature = "ogg")]
mod ogg_demuxer;
mod types;
mod video_codecs_host;
#[cfg(any(
    all(feature = "av1", not(target_arch = "wasm32")),
    feature = "vp8",
    feature = "vp9"
))]
mod video_picture;
mod video_timestamp;
#[cfg(feature = "vp8")]
mod vp8_packet_decoder;
#[cfg(feature = "vp9")]
mod vp9_packet_decoder;
#[cfg(feature = "webm")]
mod webm_demuxer;
mod y4m_decoder;

pub mod contract;

pub use contract::VideoCodecsHost;
pub use contract::VideoCodecsHostDecodeExplanation;
pub use contract::VideoCodecsHostDecodeExplanationReason;
pub use contract::VideoCodecsHostOptions;
pub use contract::VideoCodecsHostOptionsExplanation;
pub use contract::VideoCodecsHostOptionsExplanationReason;
pub use contract::create_video_codecs_host;
pub use contract::create_video_codecs_host_options;
pub use contract::decode_video_with_video_codecs_host;
pub use contract::dispose_video_codecs_host;
pub use contract::explain_video_codecs_host_decode;
pub use contract::explain_video_codecs_host_options;
pub use contract::get_video_codecs_host_decode_capabilities;
pub use contract::get_video_codecs_host_provider;
pub use contract::is_video_codecs_host_disposed;
#[cfg(all(feature = "av1", not(target_arch = "wasm32")))]
pub use contract::register_av1_video_packet_decoder;
pub use contract::register_ivf_video_demuxer;
#[cfg(feature = "mp4")]
pub use contract::register_mp4_video_demuxer;
#[cfg(feature = "ogg")]
pub use contract::register_ogg_video_demuxer;
pub use contract::register_video_codecs_host_stream_codecs;
#[cfg(feature = "vp8")]
pub use contract::register_vp8_video_packet_decoder;
#[cfg(feature = "vp9")]
pub use contract::register_vp9_video_packet_decoder;
#[cfg(feature = "webm")]
pub use contract::register_webm_video_demuxer;
