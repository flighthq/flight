//! flight-compiler: rust-only

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

mod register_ivf_video_demuxer {
    use super::*;

    #[test]
    fn registers_under_its_mime_types() {
        let mut registry = create_video_codec_registry();
        register_ivf_video_demuxer(&mut registry);
        assert!(registry.demuxers.contains_key("video/x-ivf"));
        assert_eq!(registry.decoders.len(), 0);
    }

    #[test]
    fn times_frames_from_the_header_time_base() {
        let registry = create_echo_registry(register_ivf_video_demuxer, "test");
        let frames = [[10u8], [20], [30]];
        let packets: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(index, data)| MuxedPacket {
                data,
                is_keyframe: false,
                ticks: [0, 1, 3][index],
            })
            .collect();
        let bytes = write_ivf(b"TEST", 2, 2, 30, 1, &packets);
        assert_eq!(
            read_echo_timeline(&registry, bytes, "video/x-ivf"),
            [
                (0, Some(33_333), 10, false),
                (33_333, Some(66_666), 20, false),
                (100_000, None, 30, false),
            ]
        );
    }

    #[test]
    fn reports_a_truncated_frame() {
        let registry = create_echo_registry(register_ivf_video_demuxer, "test");
        let mut bytes = write_ivf(
            b"TEST",
            2,
            2,
            30,
            1,
            &[MuxedPacket {
                data: &[1, 2, 3, 4],
                is_keyframe: false,
                ticks: 0,
            }],
        );
        bytes.truncate(bytes.len() - 2);
        let limits = create_video_stream_limits();
        let mut stream =
            open_video_stream(&registry, bytes.into(), "video/x-ivf", &limits, None).unwrap();
        let failure = read_video_stream_picture(&mut stream, None).unwrap_err();
        assert_eq!(failure.reason, VideoStreamFailureReason::TruncatedInput);
    }
}
