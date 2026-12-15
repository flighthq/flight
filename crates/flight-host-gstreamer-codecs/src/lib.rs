#![doc = include_str!("../README.md")]

mod annexb;
mod gstreamer_api;
mod gstreamer_video_decoder;

pub mod contract;

pub use contract::AnnexBConfig;
pub use contract::AnnexBLengthPrefixedConfig;
pub use contract::GstreamerApi;
pub use contract::GstreamerApiExplanationReason;
pub use contract::GstreamerMapInfo;
pub use contract::append_annexb_packet;
pub use contract::explain_gstreamer_api;
pub use contract::load_gstreamer_api;
pub use contract::parse_annexb_config;
pub use contract::register_gstreamer_video_packet_decoders;
