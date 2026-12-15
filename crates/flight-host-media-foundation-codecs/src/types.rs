//! flight-compiler: rust-only

use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_audio::{HostAudioCodecCapability, HostAudioDecodeCapabilities};
use flight_host::ProviderRef;

/// The Media Foundation entry points the decoders call, read from the installed system libraries
/// at run time by `load_media_foundation_api`. Building Flight never links Media Foundation, so a
/// Windows edition without it (an N edition lacking the Media Feature Pack) still starts and
/// simply has no provider. Off Windows the value cannot be made.
#[derive(Clone, Copy)]
pub struct MediaFoundationApi {
    #[cfg(windows)]
    pub(crate) entries: crate::windows_api::MediaFoundationEntries,
    #[cfg(not(windows))]
    pub(crate) unconstructible: MediaFoundationUnavailable,
}

/// Why `load_media_foundation_api` returned `None`, or `Ready` when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationApiExplanationReason {
    Ready = 0,
    /// The build target is not Windows; Media Foundation exists only there.
    UnsupportedPlatform = 1,
    /// `mfplat.dll` is absent: a Windows N or KN edition without the Media Feature Pack.
    PlatformLibraryMissing = 2,
    /// `mfreadwrite.dll` is absent, so the source reader the audio decode needs is unavailable.
    ReaderLibraryMissing = 3,
    /// A library loaded but lacks an entry point the decoders call.
    EntryPointMissing = 4,
    /// `MFStartup` refused to initialize Media Foundation.
    StartupFailed = 5,
}

/// Why `explain_media_foundation_codec` reports a codec unusable, or `Ready` when a decoder for it
/// is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationCodecExplanationReason {
    Ready = 0,
    /// The key is not one this provider decodes (`avc1`, `hvc1` or `mp4a`).
    UnknownCodec = 1,
    /// Media Foundation is present but no synchronous decoder for the codec is registered. On
    /// stock Windows this is usual for H.265, whose decoder ships separately as the HEVC Video
    /// Extensions, and for every codec on an N edition.
    DecoderMissing = 2,
}

/// Media Foundation AAC decoding and its borrowed capability records: the `aac` slot (ADTS) and the
/// `mp4` slot (an audio track in MP4 or M4A). Plain host data, not an Entity. Disposing or dropping
/// it makes every retained capability callback fail closed.
pub struct MediaFoundationAudioHost {
    pub(crate) api: MediaFoundationApi,
    pub(crate) codec: HostAudioCodecCapability,
    pub(crate) decode: HostAudioDecodeCapabilities,
    pub(crate) options: MediaFoundationAudioHostOptions,
    pub(crate) provider: ProviderRef,
    pub(crate) state: Arc<MediaFoundationAudioHostState>,
}

/// Plain-data limits checked before decoded sample storage is allocated or grown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFoundationAudioHostOptions {
    /// Most channels a decoded buffer may carry, from 1 to the AudioBuffer maximum of 32.
    pub max_channels: usize,
    /// Most decoded samples, counted as frames times channels, one decode may produce.
    pub max_decoded_samples: usize,
    /// Most encoded bytes one decode accepts.
    pub max_encoded_bytes: usize,
}

/// Why `create_media_foundation_audio_host` rejects a set of options, or `Valid` when it accepts
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationAudioHostOptionsExplanationReason {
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
pub struct MediaFoundationAudioHostOptionsExplanation {
    pub message: String,
    pub reason: MediaFoundationAudioHostOptionsExplanationReason,
}

/// The containers the audio host routes a MIME type to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationAudioFormat {
    /// AAC in ADTS framing (`audio/aac`, `audio/aacp`).
    Aac = 0,
    /// An audio track in an MP4 or M4A file (`audio/mp4`, `audio/m4a`, `audio/x-m4a`).
    Mp4 = 1,
}

/// Why an audio decode returned `None`, or `Ready` when the same call produces a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationAudioDecodeExplanationReason {
    Ready = 0,
    /// The host was disposed or dropped before or during the decode.
    Disposed = 1,
    /// The caller's abort signal fired before or during the decode.
    Aborted = 2,
    /// The MIME type names no container this host decodes.
    UnsupportedMimeType = 3,
    /// No AAC decoder is registered with Media Foundation on this machine.
    DecoderMissing = 4,
    /// The encoded input holds no bytes.
    EmptyInput = 5,
    /// The encoded input is longer than `max_encoded_bytes`.
    InputTooLarge = 6,
    /// Media Foundation could not read the input as the requested container.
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
    /// Media Foundation failed while decoding a sample.
    DecodeFailed = 13,
}

/// Plain-data answer to why an audio decode returned `None`. `message` is empty when `Ready`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaFoundationAudioDecodeExplanation {
    pub message: String,
    pub reason: MediaFoundationAudioDecodeExplanationReason,
}

/// How a decoded picture's planes are laid out in a Media Foundation output buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum MediaFoundationPictureLayout {
    /// A luma plane then one interleaved U/V plane at half height.
    Nv12 = 0,
    /// A luma plane then separate U and V planes, each at half width and half height.
    I420 = 1,
}

/// The provider value behind a Media Foundation audio host's capabilities: identity only.
pub(crate) struct MediaFoundationAudioHostProvider;

pub(crate) struct MediaFoundationAudioHostState {
    pub(crate) alive: AtomicBool,
}

/// An uninhabited marker: a `MediaFoundationApi` can be made only where Media Foundation exists.
#[cfg(not(windows))]
#[derive(Clone, Copy)]
pub(crate) enum MediaFoundationUnavailable {}
