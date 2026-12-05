use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use flight_host::ProviderRef;
use flight_video_codec::HostVideoDecodeCapabilities;

/// A Rust-native Y4M decode service. Plain host data, not an Entity, with no process-global state.
pub struct VideoCodecsHost {
    pub(crate) decode: HostVideoDecodeCapabilities,
    pub(crate) options: VideoCodecsHostOptions,
    pub(crate) provider: ProviderRef,
    pub(crate) state: Arc<VideoCodecsHostState>,
}

/// Plain-data limits checked before encoded input is read or decoded frame storage is allocated.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoCodecsHostOptions {
    pub max_decoded_bytes: usize,
    pub max_encoded_bytes: usize,
    pub max_frames: usize,
    pub max_header_bytes: usize,
    pub max_height: usize,
    pub max_width: usize,
}

/// Why a decode returned `None`, or `Ready` when the same call produces a video.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoCodecsHostDecodeExplanationReason {
    Ready = 0,
    Disposed = 1,
    Aborted = 2,
    UnsupportedMimeType = 3,
    EmptyInput = 4,
    InputTooLarge = 5,
    MalformedInput = 6,
    TruncatedInput = 7,
    UnsupportedChroma = 8,
    UnsupportedInterlace = 9,
    InvalidDimensions = 10,
    InvalidFrameRate = 11,
    NoVideoFrames = 12,
    ResourceLimitExceeded = 13,
}

/// Plain-data answer to why a decode returned `None`. `message` is empty when `Ready`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoCodecsHostDecodeExplanation {
    pub message: String,
    pub reason: VideoCodecsHostDecodeExplanationReason,
}

/// Why `create_video_codecs_host` rejects limits, or `Valid` when it accepts them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum VideoCodecsHostOptionsExplanationReason {
    Valid = 0,
    MaxDecodedBytesZero = 1,
    MaxEncodedBytesZero = 2,
    MaxFramesZero = 3,
    MaxHeaderBytesZero = 4,
    MaxHeightZero = 5,
    MaxWidthZero = 6,
}

/// Plain-data answer to why options were rejected. `message` is empty when `Valid`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VideoCodecsHostOptionsExplanation {
    pub message: String,
    pub reason: VideoCodecsHostOptionsExplanationReason,
}

pub(crate) struct VideoCodecsHostProvider;

pub(crate) struct VideoCodecsHostState {
    pub(crate) alive: AtomicBool,
}
