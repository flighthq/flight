#![doc = include_str!("../README.md")]

mod mediacodec_api;
mod mediacodec_video_decoder;

pub mod contract;

pub use contract::MediaCodecApi;
pub use contract::MediaCodecApiExplanationReason;
pub use contract::MediaCodecBufferInfo;
pub use contract::explain_mediacodec_api;
pub use contract::load_mediacodec_api;
pub use contract::register_mediacodec_video_packet_decoders;
