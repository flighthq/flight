//! flight-compiler: rust-only

use flight_video_codec::VideoCodecRegistry;

use crate::types::MediaFoundationApi;

/// Registers decoders for `avc1` (H.264) and `hvc1` (H.265) that hand Annex B access units to the
/// first synchronous Media Foundation decoder registered for the codec and read 8-bit I420
/// pictures back, cropped to the decoder's display aperture, with the matrix and range it reports.
/// Length-prefixed MP4 and Matroska samples and their `avcC` or `hvcC` parameter sets are rewritten
/// to Annex B first. Each picture keeps the timestamp of the packet it decoded from, so decode-order
/// packets come out in presentation order.
///
/// Registration never touches the machine: whether a stream decodes depends on what is installed.
/// A missing decoder fails the stream as `DecoderFailed` when it opens, and
/// `explain_media_foundation_codec` says why (H.265 needs the HEVC Video Extensions on stock
/// Windows). Hardware-only (asynchronous) decoders are not used.
pub fn register_media_foundation_video_packet_decoders(
    api: &MediaFoundationApi,
    registry: &mut VideoCodecRegistry,
) {
    #[cfg(windows)]
    {
        crate::windows_video::register_windows_media_foundation_video_packet_decoders(
            api, registry,
        );
    }
    #[cfg(not(windows))]
    {
        let _ = registry;
        match api.unconstructible {}
    }
}
