//! flight-compiler: rust-only

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_audio::{HostAudioCodecCapability, HostAudioDecodeCapabilities};
use flight_host::ProviderRef;

use crate::mediacodec_api::MediaCodecAudioApi;

/// MediaCodec AAC decoding and its borrowed capability records: the `aac` slot (ADTS) and the
/// `mp4` slot (an audio track in MP4 or M4A). Plain host data, not an Entity. Disposing or dropping
/// it makes every retained capability callback fail closed.
pub struct MediaCodecAudioHost {
    pub(crate) api: MediaCodecAudioApi,
    pub(crate) codec: HostAudioCodecCapability,
    pub(crate) decode: HostAudioDecodeCapabilities,
    pub(crate) options: MediaCodecAudioHostOptions,
    pub(crate) provider: ProviderRef,
    pub(crate) state: Arc<MediaCodecAudioHostState>,
}

/// Plain-data limits checked before decoded sample storage is allocated or grown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCodecAudioHostOptions {
    /// Most channels a decoded buffer may carry, from 1 to the AudioBuffer maximum of 32.
    pub max_channels: usize,
    /// Most decoded samples, counted as frames times channels, one decode may produce.
    pub max_decoded_samples: usize,
    /// Most encoded bytes one decode accepts.
    pub max_encoded_bytes: usize,
}

/// Why `create_mediacodec_audio_host` rejects a set of options, or `Valid` when it accepts
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaCodecAudioHostOptionsExplanationReason {
    Valid = 0,
    /// `max_channels` is zero or above the AudioBuffer maximum of 32.
    MaxChannelsOutOfRange = 1,
    /// `max_decoded_samples` is zero.
    MaxDecodedSamplesZero = 2,
    /// `max_encoded_bytes` is zero.
    MaxEncodedBytesZero = 3,
}

/// Plain-data answer to why options were rejected. `message` is empty when `Valid`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCodecAudioHostOptionsExplanation {
    pub message: String,
    pub reason: MediaCodecAudioHostOptionsExplanationReason,
}

/// The containers the audio host routes a MIME type to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaCodecAudioFormat {
    /// AAC in ADTS framing (`audio/aac`, `audio/aacp`).
    Aac = 0,
    /// An audio track in an MP4 or M4A file (`audio/mp4`, `audio/m4a`, `audio/x-m4a`).
    Mp4 = 1,
}

/// Why an audio decode returned `None`, or `Ready` when the same call produces a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaCodecAudioDecodeExplanationReason {
    Ready = 0,
    /// The host was disposed or dropped before or during the decode.
    Disposed = 1,
    /// The caller's abort signal fired before or during the decode.
    Aborted = 2,
    /// The MIME type names no container this host decodes.
    UnsupportedMimeType = 3,
    /// The device has no MediaCodec decoder for AAC.
    DecoderMissing = 4,
    /// The encoded input holds no bytes.
    EmptyInput = 5,
    /// The encoded input is longer than `max_encoded_bytes`.
    InputTooLarge = 6,
    /// MediaCodec could not read the input as the requested container.
    MalformedInput = 7,
    /// The container holds no audio track.
    NoAudioStream = 8,
    /// The stream declares zero channels or more than an AudioBuffer can hold.
    UnsupportedChannelCount = 9,
    /// The stream's sample rate is outside the AudioBuffer range of 3,000 to 768,000 Hz.
    UnsupportedSampleRate = 10,
    /// The stream decodes to zero frames, which an AudioBuffer cannot represent.
    NoAudioFrames = 11,
    /// The stream exceeds `max_channels` or `max_decoded_samples`.
    ResourceLimitExceeded = 12,
    /// MediaCodec failed while decoding a packet.
    DecodeFailed = 13,
}

/// Plain-data answer to why an audio decode returned `None`. `message` is empty when `Ready`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaCodecAudioDecodeExplanation {
    pub message: String,
    pub reason: MediaCodecAudioDecodeExplanationReason,
}

/// The provider value behind a MediaCodec audio host's capabilities: identity only.
pub(crate) struct MediaCodecAudioHostProvider;

pub(crate) struct MediaCodecAudioHostState {
    pub(crate) alive: AtomicBool,
}
