#![doc = include_str!("../README.md")]

mod media_foundation_api;
mod media_foundation_audio_host;
mod media_foundation_picture;
mod media_foundation_video_decoder;
mod types;
#[cfg(windows)]
mod windows_api;
#[cfg(windows)]
mod windows_audio;
#[cfg(windows)]
mod windows_codecs;
#[cfg(windows)]
mod windows_video;

pub mod contract;

pub use contract::MediaFoundationApi;
pub use contract::MediaFoundationApiExplanationReason;
pub use contract::MediaFoundationAudioDecodeExplanation;
pub use contract::MediaFoundationAudioDecodeExplanationReason;
pub use contract::MediaFoundationAudioFormat;
pub use contract::MediaFoundationAudioHost;
pub use contract::MediaFoundationAudioHostOptions;
pub use contract::MediaFoundationAudioHostOptionsExplanation;
pub use contract::MediaFoundationAudioHostOptionsExplanationReason;
pub use contract::MediaFoundationCodecExplanationReason;
pub use contract::MediaFoundationPictureLayout;
pub use contract::copy_media_foundation_picture_planes;
pub use contract::create_media_foundation_audio_host;
pub use contract::create_media_foundation_audio_host_options;
pub use contract::create_media_foundation_video_stream_codec_registration;
pub use contract::decode_audio_with_media_foundation_audio_host;
pub use contract::deinterleave_media_foundation_float_samples;
pub use contract::dispose_media_foundation_audio_host;
pub use contract::explain_media_foundation_api;
pub use contract::explain_media_foundation_audio_host_decode;
pub use contract::explain_media_foundation_audio_host_options;
pub use contract::explain_media_foundation_codec;
pub use contract::get_media_foundation_audio_host_codec_capability;
pub use contract::get_media_foundation_audio_host_decode_capabilities;
pub use contract::get_media_foundation_audio_host_provider;
pub use contract::is_media_foundation_audio_host_disposed;
pub use contract::load_media_foundation_api;
pub use contract::register_media_foundation_video_packet_decoders;
pub use contract::resolve_media_foundation_audio_format;
