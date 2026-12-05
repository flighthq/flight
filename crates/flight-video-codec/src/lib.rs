#![doc = include_str!("../README.md")]

mod types;

pub mod contract;

pub use contract::DecodedVideo;
pub use contract::DecodedVideoFrame;
pub use contract::HostVideoDecodeCapabilities;
pub use contract::HostVideoDecodeFormatCapability;
pub use contract::VideoDecodeFuture;
