//! flight-compiler: rust-only

use crate::types::*;

/// Reports why `load_media_foundation_api` returns `None`, or `Ready` when it loads.
pub fn explain_media_foundation_api() -> MediaFoundationApiExplanationReason {
    #[cfg(windows)]
    {
        return match crate::windows_api::read_media_foundation_entries() {
            Ok(_) => MediaFoundationApiExplanationReason::Ready,
            Err(reason) => reason,
        };
    }
    #[cfg(not(windows))]
    {
        return MediaFoundationApiExplanationReason::UnsupportedPlatform;
    }
}

/// Reports why a codec key cannot decode through this provider, or `Ready` when Media Foundation
/// has a synchronous decoder registered for it. Keys are the stream registry's: `avc1` (H.264),
/// `hvc1` (H.265) and `mp4a` (AAC). The answer reflects the machine, not the build: H.265 is
/// `DecoderMissing` on Windows without the HEVC Video Extensions installed.
pub fn explain_media_foundation_codec(
    api: &MediaFoundationApi,
    codec: &str,
) -> MediaFoundationCodecExplanationReason {
    #[cfg(windows)]
    {
        return crate::windows_codecs::explain_windows_media_foundation_codec(api, codec);
    }
    #[cfg(not(windows))]
    {
        let _ = codec;
        match api.unconstructible {}
    }
}

/// Opens the system's Media Foundation libraries from System32, reads every entry point and
/// starts Media Foundation (`MFStartup`, lite mode). `None` off Windows, on an edition without
/// Media Foundation, or when startup fails; `explain_media_foundation_api` says which. The
/// libraries stay loaded and Media Foundation stays started for the life of the process, because
/// retained decoders hold pointers into them. Loading twice is harmless.
pub fn load_media_foundation_api() -> Option<MediaFoundationApi> {
    #[cfg(windows)]
    {
        return crate::windows_api::read_media_foundation_entries()
            .ok()
            .map(|entries| MediaFoundationApi { entries });
    }
    #[cfg(not(windows))]
    {
        return None;
    }
}
