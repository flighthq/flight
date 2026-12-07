#![doc = include_str!("../README.md")]

mod cpal_host;

pub mod contract;

pub use contract::CpalHost;
pub use contract::SoftwareAudioDeviceStatus;
pub use contract::create_cpal_host;
pub use contract::destroy_cpal_host;
pub use contract::get_cpal_host_audio_capabilities;
pub use contract::get_cpal_host_audio_device_status;
pub use contract::pump_cpal_host;
