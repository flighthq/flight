#![doc = include_str!("../README.md")]

mod videotoolbox_api;
mod videotoolbox_video_decoder;

pub mod contract;

pub use contract::VideoToolboxApi;
pub use contract::VideoToolboxApiExplanationReason;
pub use contract::VideoToolboxOutputCallbackRecord;
pub use contract::VideoToolboxSampleTimingInfo;
pub use contract::VideoToolboxSymbol;
pub use contract::VideoToolboxTime;
pub use contract::create_videotoolbox_video_stream_codec_registration;
pub use contract::explain_videotoolbox_api;
pub use contract::load_videotoolbox_api;
pub use contract::register_videotoolbox_video_packet_decoders;
