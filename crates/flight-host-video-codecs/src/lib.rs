#![doc = include_str!("../README.md")]

mod decoded_video;
mod types;
mod video_codecs_host;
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
