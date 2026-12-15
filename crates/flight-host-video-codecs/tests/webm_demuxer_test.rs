//! flight-compiler: rust-only

#![cfg(feature = "webm")]

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

mod register_webm_video_demuxer {
    use super::*;

    #[test]
    fn registers_under_its_mime_types() {
        let mut registry = create_video_codec_registry();
        register_webm_video_demuxer(&mut registry);
        assert!(registry.demuxers.contains_key("video/webm"));
        assert!(registry.demuxers.contains_key("video/x-matroska"));
        assert_eq!(registry.decoders.len(), 0);
    }

    #[test]
    fn times_blocks_from_the_timestamp_scale() {
        let registry = create_echo_registry(register_webm_video_demuxer, "v_test");
        let frames = [[5u8], [6], [7]];
        let packets: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(index, data)| MuxedPacket {
                data,
                is_keyframe: index == 0,
                ticks: [0, 40, 100][index],
            })
            .collect();
        let bytes = write_webm("V_TEST", 2, 2, &packets);
        assert_eq!(
            read_echo_timeline(&registry, bytes, "video/webm"),
            [
                (0, Some(40_000), 5, true),
                (40_000, Some(60_000), 6, false),
                (100_000, None, 7, false),
            ]
        );
    }

    #[test]
    fn rejects_input_that_is_not_matroska() {
        let registry = create_codec_registry(&[register_webm_video_demuxer]);
        let limits = create_video_stream_limits();
        let failure = open_video_stream(
            &registry,
            vec![1, 2, 3, 4].into(),
            "video/webm",
            &limits,
            None,
        )
        .err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::UnsupportedContainer)
        );
    }
}
