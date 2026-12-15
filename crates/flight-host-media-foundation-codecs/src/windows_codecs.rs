//! flight-compiler: rust-only

use windows::Win32::Media::MediaFoundation::{
    MFAudioFormat_AAC, MFMediaType_Audio, MFMediaType_Video, MFT_CATEGORY_AUDIO_DECODER,
    MFT_CATEGORY_VIDEO_DECODER, MFVideoFormat_H264, MFVideoFormat_HEVC,
};

use crate::types::{MediaFoundationApi, MediaFoundationCodecExplanationReason};
use crate::windows_api::{ensure_media_foundation_thread, enumerate_media_foundation_decoders};

pub(crate) fn explain_windows_media_foundation_codec(
    api: &MediaFoundationApi,
    codec: &str,
) -> MediaFoundationCodecExplanationReason {
    let (category, major, subtype) = match codec {
        "avc1" => (
            MFT_CATEGORY_VIDEO_DECODER,
            MFMediaType_Video,
            MFVideoFormat_H264,
        ),
        "hvc1" => (
            MFT_CATEGORY_VIDEO_DECODER,
            MFMediaType_Video,
            MFVideoFormat_HEVC,
        ),
        "mp4a" => (
            MFT_CATEGORY_AUDIO_DECODER,
            MFMediaType_Audio,
            MFAudioFormat_AAC,
        ),
        _ => return MediaFoundationCodecExplanationReason::UnknownCodec,
    };
    ensure_media_foundation_thread();
    if enumerate_media_foundation_decoders(&api.entries, category, major, subtype).is_empty() {
        return MediaFoundationCodecExplanationReason::DecoderMissing;
    }
    return MediaFoundationCodecExplanationReason::Ready;
}
