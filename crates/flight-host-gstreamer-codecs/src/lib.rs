#![doc = include_str!("../README.md")]

mod gstreamer_api;
mod gstreamer_video_decoder;

pub mod contract;

pub use contract::GstreamerApi;
pub use contract::GstreamerApiExplanationReason;
pub use contract::GstreamerMapInfo;
pub use contract::create_gstreamer_video_stream_codec_registration;
pub use contract::explain_gstreamer_api;
pub use contract::load_gstreamer_api;
pub use contract::register_gstreamer_video_packet_decoders;
