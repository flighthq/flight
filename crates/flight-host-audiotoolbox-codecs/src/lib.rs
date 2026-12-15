#![doc = include_str!("../README.md")]

mod audiotoolbox_api;
mod audiotoolbox_audio_decoder;
mod audiotoolbox_audio_host;
mod types;

pub mod contract;

pub use contract::AudioToolboxApi;
pub use contract::AudioToolboxApiExplanationReason;
pub use contract::AudioToolboxAudioDecodeExplanation;
pub use contract::AudioToolboxAudioDecodeExplanationReason;
pub use contract::AudioToolboxAudioFormat;
pub use contract::AudioToolboxAudioHost;
pub use contract::AudioToolboxAudioHostOptions;
pub use contract::AudioToolboxAudioHostOptionsExplanation;
pub use contract::AudioToolboxAudioHostOptionsExplanationReason;
pub use contract::AudioToolboxBuffer;
pub use contract::AudioToolboxBufferList;
pub use contract::AudioToolboxGetSizeCallback;
pub use contract::AudioToolboxReadCallback;
pub use contract::AudioToolboxStreamDescription;
pub use contract::create_audiotoolbox_audio_host;
pub use contract::create_audiotoolbox_audio_host_options;
pub use contract::decode_audio_with_audiotoolbox_audio_host;
pub use contract::dispose_audiotoolbox_audio_host;
pub use contract::explain_audiotoolbox_api;
pub use contract::explain_audiotoolbox_audio_host_decode;
pub use contract::explain_audiotoolbox_audio_host_options;
pub use contract::get_audiotoolbox_audio_host_codec_capability;
pub use contract::get_audiotoolbox_audio_host_decode_capabilities;
pub use contract::get_audiotoolbox_audio_host_provider;
pub use contract::is_audiotoolbox_audio_host_disposed;
pub use contract::load_audiotoolbox_api;
pub use contract::resolve_audiotoolbox_audio_format;
