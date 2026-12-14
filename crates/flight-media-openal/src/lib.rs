#![doc = include_str!("../README.md")]

mod openal_api;
mod openal_audio_host;
mod openal_environment_reverb_effect;

pub mod contract;

pub use contract::OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND;
pub use contract::OpenAlApi;
pub use contract::OpenAlApiExplanationReason;
pub use contract::OpenAlAudioDeviceExplanationReason;
pub use contract::OpenAlAudioHost;
pub use contract::OpenAlEnvironmentReverbEffect;
pub use contract::create_openal_audio_host;
pub use contract::create_openal_environment_reverb_effect;
pub use contract::destroy_openal_audio_host;
pub use contract::explain_openal_api;
pub use contract::explain_openal_audio_device;
pub use contract::get_openal_audio_host_capabilities;
pub use contract::initialize_openal_environment_reverb_effect;
pub use contract::list_openal_output_devices;
pub use contract::load_openal_api;
pub use contract::pump_openal_audio_host;
