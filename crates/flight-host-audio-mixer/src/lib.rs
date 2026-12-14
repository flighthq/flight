#![doc = include_str!("../README.md")]

mod audio_effect_processor;
mod audio_spatial_processor;
mod software_audio_mixer;

pub mod contract;

pub use contract::SoftwareAudioCommand;
pub use contract::SoftwareAudioDeviceStatus;
pub use contract::SoftwareAudioMixer;
pub use contract::create_software_audio_mixer;
pub use contract::create_software_audio_mixer_capabilities;
pub use contract::dispatch_software_audio_mixer_callbacks;
pub use contract::dispose_software_audio_mixer;
pub use contract::get_software_audio_device_status;
pub use contract::mix_software_audio_frames;
pub use contract::set_software_audio_device_sample_rate;
pub use contract::set_software_audio_device_status;
pub use contract::take_software_audio_mixer_commands;
