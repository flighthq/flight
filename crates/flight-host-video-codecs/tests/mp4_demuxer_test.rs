//! flight-compiler: rust-only

#![cfg(feature = "mp4")]

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

mod register_mp4_video_demuxer {
    use super::*;

    #[test]
    fn registers_under_its_mime_types() {
        let mut registry = create_video_codec_registry();
        register_mp4_video_demuxer(&mut registry);
        assert!(registry.demuxers.contains_key("video/mp4"));
        assert_eq!(registry.decoders.len(), 0);
    }

    #[test]
    fn applies_composition_offsets_and_sync_samples() {
        let registry = create_echo_registry(register_mp4_video_demuxer, "test");
        let frames = [[1u8], [2], [3]];
        let packets: Vec<_> = frames
            .iter()
            .enumerate()
            .map(|(index, data)| MuxedPacket {
                data,
                is_keyframe: index == 0,
                ticks: index as u64 * 512,
            })
            .collect();
        let bytes = write_mp4(b"test", 2, 2, 12_800, &packets, Some(&[1024, -512, 0]));
        assert_eq!(
            read_echo_timeline(&registry, bytes, "video/mp4"),
            [
                (80_000, Some(40_000), 1, true),
                (0, Some(40_000), 2, false),
                (80_000, Some(40_000), 3, false),
            ]
        );
    }

    #[test]
    fn names_an_avc_track_so_a_platform_decoder_can_claim_it() {
        let registry = create_codec_registry(&[register_mp4_video_demuxer]);
        let bytes = write_mp4(
            b"avc1",
            2,
            2,
            30,
            &[MuxedPacket {
                data: &[0],
                is_keyframe: true,
                ticks: 0,
            }],
            None,
        );
        let limits = create_video_stream_limits();
        let failure = open_video_stream(&registry, bytes.into(), "video/mp4", &limits, None).err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::UnsupportedCodec)
        );
        let echo = create_echo_registry(register_mp4_video_demuxer, "avc1");
        let bytes = write_mp4(
            b"avc1",
            2,
            2,
            30,
            &[MuxedPacket {
                data: &[7],
                is_keyframe: true,
                ticks: 0,
            }],
            None,
        );
        assert_eq!(
            read_echo_timeline(&echo, bytes, "video/mp4"),
            [(0, Some(33_333), 7, true)]
        );
    }

    #[test]
    fn rejects_a_sample_table_pointing_past_the_file() {
        let registry = create_echo_registry(register_mp4_video_demuxer, "test");
        let mut bytes = write_mp4(
            b"test",
            2,
            2,
            30,
            &[MuxedPacket {
                data: &[1, 2, 3, 4],
                is_keyframe: true,
                ticks: 0,
            }],
            None,
        );
        bytes.truncate(bytes.len() - 2);
        let limits = create_video_stream_limits();
        let failure = open_video_stream(&registry, bytes.into(), "video/mp4", &limits, None).err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::TruncatedInput)
        );
    }
}
