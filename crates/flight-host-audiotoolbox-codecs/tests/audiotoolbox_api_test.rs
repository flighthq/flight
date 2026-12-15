use flight_host_audiotoolbox_codecs::*;

mod explain_audiotoolbox_api {
    use super::*;

    #[test]
    fn agrees_with_load() {
        let reason = explain_audiotoolbox_api();
        assert_eq!(
            load_audiotoolbox_api().is_some(),
            reason == AudioToolboxApiExplanationReason::Ready
        );
        if cfg!(not(target_vendor = "apple")) {
            assert_eq!(reason, AudioToolboxApiExplanationReason::FrameworkMissing);
        }
    }
}

mod load_audiotoolbox_api {
    use super::*;

    #[test]
    fn has_no_provider_off_apple_platforms() {
        if cfg!(not(target_vendor = "apple")) {
            assert!(load_audiotoolbox_api().is_none());
        }
    }
}
