#![doc = include_str!("../README.md")]

mod audio_effect_processor;
mod audio_spatial_processor;
mod software_audio_mixer;

pub mod contract;

pub use contract::SoftwareAudioCommand;
pub use contract::SoftwareAudioDeviceStatus;
pub use contract::SoftwareAudioEffectProcessor;
pub use contract::SoftwareAudioEffectProcessorFactory;
pub use contract::SoftwareAudioMixer;
pub use contract::create_software_audio_compressor_effect_processor;
pub use contract::create_software_audio_delay_effect_processor;
pub use contract::create_software_audio_filter_effect_processor;
pub use contract::create_software_audio_mixer;
pub use contract::create_software_audio_mixer_capabilities;
pub use contract::create_software_audio_reverb_effect_processor;
pub use contract::dispatch_software_audio_mixer_callbacks;
pub use contract::dispose_software_audio_mixer;
pub use contract::get_software_audio_device_status;
pub use contract::is_software_audio_effect_kind_registered;
pub use contract::mix_software_audio_frames;
pub use contract::register_software_audio_effect_processor;
pub use contract::set_software_audio_device_sample_rate;
pub use contract::set_software_audio_device_status;
pub use contract::take_software_audio_mixer_commands;
