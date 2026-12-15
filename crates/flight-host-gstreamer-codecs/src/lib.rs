#![doc = include_str!("../README.md")]

mod gstreamer_api;
mod gstreamer_audio_decoder;
mod gstreamer_audio_host;
mod gstreamer_video_decoder;
mod types;

pub mod contract;

pub use contract::GstreamerApi;
pub use contract::GstreamerApiExplanationReason;
pub use contract::GstreamerAudioDecodeExplanation;
pub use contract::GstreamerAudioDecodeExplanationReason;
pub use contract::GstreamerAudioFormat;
pub use contract::GstreamerAudioHost;
pub use contract::GstreamerAudioHostOptions;
pub use contract::GstreamerAudioHostOptionsExplanation;
pub use contract::GstreamerAudioHostOptionsExplanationReason;
pub use contract::GstreamerMapInfo;
pub use contract::create_gstreamer_audio_host;
pub use contract::create_gstreamer_audio_host_options;
pub use contract::create_gstreamer_video_stream_codec_registration;
pub use contract::decode_audio_with_gstreamer_audio_host;
pub use contract::dispose_gstreamer_audio_host;
pub use contract::explain_gstreamer_api;
pub use contract::explain_gstreamer_audio_host_decode;
pub use contract::explain_gstreamer_audio_host_options;
pub use contract::get_gstreamer_audio_host_codec_capability;
pub use contract::get_gstreamer_audio_host_decode_capabilities;
pub use contract::get_gstreamer_audio_host_provider;
pub use contract::is_gstreamer_audio_host_disposed;
pub use contract::load_gstreamer_api;
pub use contract::register_gstreamer_video_packet_decoders;
pub use contract::resolve_gstreamer_audio_format;
