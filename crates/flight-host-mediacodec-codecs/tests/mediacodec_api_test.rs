use flight_host_mediacodec_codecs::*;

mod explain_mediacodec_api {
    use super::*;

    #[test]
    fn agrees_with_load() {
        let reason = explain_mediacodec_api();
        assert_eq!(
            load_mediacodec_api().is_some(),
            reason == MediaCodecApiExplanationReason::Ready
        );
        if cfg!(not(target_os = "android")) {
            assert_eq!(reason, MediaCodecApiExplanationReason::LibraryMissing);
        }
    }
}

mod explain_mediacodec_audio_api {
    use super::*;

    #[test]
    fn agrees_with_load() {
        let reason = explain_mediacodec_audio_api();
        assert_eq!(
            load_mediacodec_audio_api().is_some(),
            reason == MediaCodecApiExplanationReason::Ready
        );
        if cfg!(not(target_os = "android")) {
            assert_eq!(reason, MediaCodecApiExplanationReason::LibraryMissing);
        }
    }
}

mod load_mediacodec_api {
    use super::*;

    #[test]
    fn has_no_provider_off_android() {
        if cfg!(not(target_os = "android")) {
            assert!(load_mediacodec_api().is_none());
        }
    }
}

mod load_mediacodec_audio_api {
    use super::*;

    #[test]
    fn has_no_provider_off_android() {
        if cfg!(not(target_os = "android")) {
            assert!(load_mediacodec_audio_api().is_none());
        }
    }
}
