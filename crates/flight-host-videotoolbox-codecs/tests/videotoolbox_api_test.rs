use flight_host_videotoolbox_codecs::*;

mod explain_videotoolbox_api {
    use super::*;

    #[test]
    fn agrees_with_load() {
        let reason = explain_videotoolbox_api();
        assert_eq!(
            load_videotoolbox_api().is_some(),
            reason == VideoToolboxApiExplanationReason::Ready
        );
        if cfg!(not(target_vendor = "apple")) {
            assert_eq!(reason, VideoToolboxApiExplanationReason::FrameworkMissing);
        }
    }
}

mod load_videotoolbox_api {
    use super::*;

    #[test]
    fn has_no_provider_off_apple_platforms() {
        if cfg!(not(target_vendor = "apple")) {
            assert!(load_videotoolbox_api().is_none());
        }
    }
}
