use flight_host_gstreamer_codecs::*;
use flight_video_codec::VideoStreamFailureReason;

mod append_annexb_packet {
    use super::*;

    #[test]
    fn rewrites_each_length_prefix_as_a_start_code() {
        let config = AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
            length_size: 2,
            parameter_sets: vec![],
        });
        let mut out = vec![9];
        flight_host_gstreamer_codecs::append_annexb_packet(
            &config,
            &[0, 2, 0x65, 1, 0, 1, 0x41],
            &mut out,
        )
        .unwrap();
        assert_eq!(out, [9, 0, 0, 0, 1, 0x65, 1, 0, 0, 0, 1, 0x41]);
    }

    #[test]
    fn passes_annexb_packets_through_and_rejects_overruns() {
        let mut out = Vec::new();
        flight_host_gstreamer_codecs::append_annexb_packet(
            &AnnexBConfig::AnnexB,
            &[0, 0, 1, 5],
            &mut out,
        )
        .unwrap();
        assert_eq!(out, [0, 0, 1, 5]);
        let config = AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
            length_size: 4,
            parameter_sets: vec![],
        });
        let failure =
            flight_host_gstreamer_codecs::append_annexb_packet(&config, &[0, 0, 0, 9, 1], &mut out)
                .unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::MalformedInput);
    }
}

mod parse_annexb_config {
    use super::*;

    #[test]
    fn reads_avcc_parameter_sets_and_length_size() {
        let avcc = [1, 0x4d, 0, 0x1e, 0xfd, 0xe1, 0, 2, 0x67, 1, 1, 0, 1, 0x68];
        let config = flight_host_gstreamer_codecs::parse_annexb_config("avc1", &avcc).unwrap();
        assert_eq!(
            config,
            AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
                length_size: 2,
                parameter_sets: vec![0, 0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x68],
            })
        );
    }

    #[test]
    fn reads_hvcc_arrays() {
        let mut hvcc = vec![1];
        hvcc.extend_from_slice(&[0; 20]);
        hvcc.extend_from_slice(&[0x03, 2, 32, 0, 1, 0, 1, 0x40, 33, 0, 1, 0, 2, 0x42, 7]);
        let config = flight_host_gstreamer_codecs::parse_annexb_config("hvc1", &hvcc).unwrap();
        assert_eq!(
            config,
            AnnexBConfig::LengthPrefixed(AnnexBLengthPrefixedConfig {
                length_size: 4,
                parameter_sets: vec![0, 0, 0, 1, 0x40, 0, 0, 0, 1, 0x42, 7],
            })
        );
    }

    #[test]
    fn takes_an_empty_configuration_as_annexb_and_rejects_truncation() {
        assert_eq!(
            flight_host_gstreamer_codecs::parse_annexb_config("avc1", &[]).unwrap(),
            AnnexBConfig::AnnexB
        );
        let failure = flight_host_gstreamer_codecs::parse_annexb_config(
            "avc1",
            &[1, 0, 0, 0, 0xff, 0xe1, 0, 9],
        )
        .unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::MalformedInput);
        let failure = flight_host_gstreamer_codecs::parse_annexb_config("vp09", &[1]).unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::UnsupportedCodec);
    }
}
