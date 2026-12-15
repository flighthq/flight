use flight_host_gstreamer_codecs::*;

mod explain_gstreamer_api {
    use super::*;

    #[test]
    fn agrees_with_load() {
        let reason = flight_host_gstreamer_codecs::explain_gstreamer_api();
        assert_eq!(
            reason == GstreamerApiExplanationReason::Ready,
            load_gstreamer_api().is_some()
        );
    }
}

mod load_gstreamer_api {
    // Loading twice is safe: GStreamer initializes once and both tables point at the same library.
    #[test]
    fn loads_repeatably_when_installed() {
        let first = flight_host_gstreamer_codecs::load_gstreamer_api();
        let second = flight_host_gstreamer_codecs::load_gstreamer_api();
        assert_eq!(first.is_some(), second.is_some());
        if let (Some(first), Some(second)) = (first, second) {
            assert_eq!(first.parse_launch as usize, second.parse_launch as usize);
        }
    }
}
