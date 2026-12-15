use flight_host_media_foundation_codecs::*;

use crate::support::*;

mod explain_media_foundation_api {
    use super::*;

    // Off Windows there is no Media Foundation to load, and the explanation says so rather than
    // naming a missing library.
    #[cfg(not(windows))]
    #[test]
    fn reports_an_unsupported_platform_off_windows() {
        assert_eq!(
            explain_media_foundation_api(),
            MediaFoundationApiExplanationReason::UnsupportedPlatform
        );
    }

    // On Windows the explanation agrees with whether the load succeeds.
    #[cfg(windows)]
    #[test]
    fn agrees_with_the_load_on_windows() {
        let ready = explain_media_foundation_api() == MediaFoundationApiExplanationReason::Ready;
        assert_eq!(ready, load_media_foundation_api().is_some());
    }
}

mod explain_media_foundation_codec {
    use super::*;

    #[test]
    fn rejects_a_key_this_provider_does_not_decode() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        assert_eq!(
            explain_media_foundation_codec(&api, "vp09"),
            MediaFoundationCodecExplanationReason::UnknownCodec
        );
    }

    // Each key this provider registers resolves to a machine answer, never an unknown codec.
    #[test]
    fn answers_for_every_registered_key() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        for codec in ["avc1", "hvc1", "mp4a"] {
            let reason = explain_media_foundation_codec(&api, codec);
            eprintln!("{codec}: {reason:?}");
            assert_ne!(reason, MediaFoundationCodecExplanationReason::UnknownCodec);
        }
    }
}

mod load_media_foundation_api {
    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn returns_none_off_windows() {
        assert!(load_media_foundation_api().is_none());
    }

    // Loading twice is harmless: Media Foundation's startup is reference counted.
    #[cfg(windows)]
    #[test]
    fn loads_repeatedly() {
        if load_test_media_foundation().is_none() {
            return;
        }
        assert!(load_media_foundation_api().is_some());
    }
}
