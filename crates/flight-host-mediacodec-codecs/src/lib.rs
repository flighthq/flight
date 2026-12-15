#![doc = include_str!("../README.md")]

mod mediacodec_api;
mod mediacodec_audio_decoder;
mod mediacodec_audio_host;
mod mediacodec_video_decoder;
mod types;

pub mod contract;

pub use contract::MediaCodecApi;
pub use contract::MediaCodecApiExplanationReason;
pub use contract::MediaCodecAudioApi;
pub use contract::MediaCodecAudioDecodeExplanation;
pub use contract::MediaCodecAudioDecodeExplanationReason;
pub use contract::MediaCodecAudioFormat;
pub use contract::MediaCodecAudioHost;
pub use contract::MediaCodecAudioHostOptions;
pub use contract::MediaCodecAudioHostOptionsExplanation;
pub use contract::MediaCodecAudioHostOptionsExplanationReason;
pub use contract::MediaCodecBufferInfo;
pub use contract::MediaCodecDataSourceClose;
pub use contract::MediaCodecDataSourceGetSize;
pub use contract::MediaCodecDataSourceReadAt;
pub use contract::create_mediacodec_audio_host;
pub use contract::create_mediacodec_audio_host_options;
pub use contract::create_mediacodec_video_stream_codec_registration;
pub use contract::decode_audio_with_mediacodec_audio_host;
pub use contract::dispose_mediacodec_audio_host;
pub use contract::explain_mediacodec_api;
pub use contract::explain_mediacodec_audio_api;
pub use contract::explain_mediacodec_audio_host_decode;
pub use contract::explain_mediacodec_audio_host_options;
pub use contract::get_mediacodec_audio_host_codec_capability;
pub use contract::get_mediacodec_audio_host_decode_capabilities;
pub use contract::get_mediacodec_audio_host_provider;
pub use contract::is_mediacodec_audio_host_disposed;
pub use contract::load_mediacodec_api;
pub use contract::load_mediacodec_audio_api;
pub use contract::register_mediacodec_video_packet_decoders;
pub use contract::resolve_mediacodec_audio_format;
