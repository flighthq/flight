//! flight-compiler: rust-only

// flight-lint: allow-file(contract-vocabulary) native library binding: the AudioToolbox structures keep their C layout and field order

use std::ffi::c_void;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_audio::{HostAudioCodecCapability, HostAudioDecodeCapabilities};
use flight_host::ProviderRef;

/// The AudioToolbox entry points the decoder calls, as plain C function pointers.
/// `load_audiotoolbox_api` fills it from the system framework at run time, so building Flight
/// never links it, and a table of other functions with the same signatures drives the same decode.
#[derive(Clone, Copy)]
pub struct AudioToolboxApi {
    pub audio_file_close: unsafe extern "C" fn(*mut c_void) -> i32,
    /// `AudioFileOpenWithCallbacks`; the write and set-size callbacks are always null.
    pub audio_file_open_with_callbacks: unsafe extern "C" fn(
        *mut c_void,
        AudioToolboxReadCallback,
        *const c_void,
        AudioToolboxGetSizeCallback,
        *const c_void,
        u32,
        *mut *mut c_void,
    ) -> i32,
    pub ext_audio_file_dispose: unsafe extern "C" fn(*mut c_void) -> i32,
    pub ext_audio_file_get_property:
        unsafe extern "C" fn(*mut c_void, u32, *mut u32, *mut c_void) -> i32,
    pub ext_audio_file_read:
        unsafe extern "C" fn(*mut c_void, *mut u32, *mut AudioToolboxBufferList) -> i32,
    pub ext_audio_file_set_property:
        unsafe extern "C" fn(*mut c_void, u32, u32, *const c_void) -> i32,
    pub ext_audio_file_wrap_audio_file_id:
        unsafe extern "C" fn(*mut c_void, u8, *mut *mut c_void) -> i32,
}

/// Why `load_audiotoolbox_api` returned `None`, or `Ready` when it loads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioToolboxApiExplanationReason {
    Ready = 0,
    FrameworkMissing = 1,
    EntryPointMissing = 2,
}

/// `AudioBuffer` as AudioToolbox lays it out. The field order is the C declaration order.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AudioToolboxBuffer {
    pub number_channels: u32,
    pub data_byte_size: u32,
    pub data: *mut c_void,
}

/// `AudioBufferList` with the single interleaved buffer the decoder reads into.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct AudioToolboxBufferList {
    pub number_buffers: u32,
    pub buffers: [AudioToolboxBuffer; 1],
}

/// `AudioFile_GetSizeProc`: the total input length for the client data.
pub type AudioToolboxGetSizeCallback = unsafe extern "C" fn(*mut c_void) -> i64;

/// `AudioFile_ReadProc`: copies up to the requested bytes from a position into a buffer and
/// reports how many it copied.
pub type AudioToolboxReadCallback =
    unsafe extern "C" fn(*mut c_void, i64, u32, *mut c_void, *mut u32) -> i32;

/// `AudioStreamBasicDescription`. The field order is the C declaration order and must not be
/// sorted.
// flight-lint: allow(f64) AudioStreamBasicDescription carries the sample rate as a C Float64
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AudioToolboxStreamDescription {
    pub sample_rate: f64,
    pub format_id: u32,
    pub format_flags: u32,
    pub bytes_per_packet: u32,
    pub frames_per_packet: u32,
    pub bytes_per_frame: u32,
    pub channels_per_frame: u32,
    pub bits_per_channel: u32,
    pub reserved: u32,
}

/// AudioToolbox AAC decoding and its borrowed capability records: the `aac` slot (ADTS) and the
/// `mp4` slot (an audio track in MP4 or M4A). Plain host data, not an Entity. Disposing or dropping
/// it makes every retained capability callback fail closed.
pub struct AudioToolboxAudioHost {
    pub(crate) api: AudioToolboxApi,
    pub(crate) codec: HostAudioCodecCapability,
    pub(crate) decode: HostAudioDecodeCapabilities,
    pub(crate) options: AudioToolboxAudioHostOptions,
    pub(crate) provider: ProviderRef,
    pub(crate) state: Arc<AudioToolboxAudioHostState>,
}

/// Plain-data limits checked before decoded sample storage is allocated or grown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioToolboxAudioHostOptions {
    /// Most channels a decoded buffer may carry, from 1 to the AudioBuffer maximum of 32.
    pub max_channels: usize,
    /// Most decoded samples, counted as frames times channels, one decode may produce.
    pub max_decoded_samples: usize,
    /// Most encoded bytes one decode accepts.
    pub max_encoded_bytes: usize,
}

/// Why `create_audiotoolbox_audio_host` rejects a set of options, or `Valid` when it accepts
/// them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioToolboxAudioHostOptionsExplanationReason {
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
pub struct AudioToolboxAudioHostOptionsExplanation {
    pub message: String,
    pub reason: AudioToolboxAudioHostOptionsExplanationReason,
}

/// The containers the audio host routes a MIME type to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioToolboxAudioFormat {
    /// AAC in ADTS framing (`audio/aac`, `audio/aacp`).
    Aac = 0,
    /// An audio track in an MP4 or M4A file (`audio/mp4`, `audio/m4a`, `audio/x-m4a`).
    Mp4 = 1,
}

/// Why an audio decode returned `None`, or `Ready` when the same call produces a buffer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioToolboxAudioDecodeExplanationReason {
    Ready = 0,
    /// The host was disposed or dropped before or during the decode.
    Disposed = 1,
    /// The caller's abort signal fired before or during the decode.
    Aborted = 2,
    /// The MIME type names no container this host decodes.
    UnsupportedMimeType = 3,
    /// Kept for parity with the other AAC providers' reasons; AudioToolbox always has a decoder.
    DecoderMissing = 4,
    /// The encoded input holds no bytes.
    EmptyInput = 5,
    /// The encoded input is longer than `max_encoded_bytes`.
    InputTooLarge = 6,
    /// AudioToolbox could not read the input as the requested container.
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
    /// AudioToolbox failed while decoding a packet.
    DecodeFailed = 13,
}

/// Plain-data answer to why an audio decode returned `None`. `message` is empty when `Ready`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioToolboxAudioDecodeExplanation {
    pub message: String,
    pub reason: AudioToolboxAudioDecodeExplanationReason,
}

/// The provider value behind a AudioToolbox audio host's capabilities: identity only.
pub(crate) struct AudioToolboxAudioHostProvider;

pub(crate) struct AudioToolboxAudioHostState {
    pub(crate) alive: AtomicBool,
}
