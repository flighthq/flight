#![cfg(feature = "ogg")]

//! flight-compiler: rust-only

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

mod register_ogg_video_demuxer {
    use super::*;

    #[test]
    fn registers_under_its_mime_types() {
        let mut registry = create_video_codec_registry();
        register_ogg_video_demuxer(&mut registry);
        assert!(registry.demuxers.contains_key("video/ogg"));
        assert_eq!(registry.decoders.len(), 0);
    }

    #[test]
    fn times_frames_from_the_stream_frame_rate() {
        let registry = create_echo_registry(register_ogg_video_demuxer, VIDEO_CODEC_VP8);
        let frames = [[0u8], [1], [0]];
        let packets: Vec<_> = frames
            .iter()
            .map(|data| MuxedPacket {
                data,
                is_keyframe: false,
                ticks: 0,
            })
            .collect();
        let bytes = write_ogg_vp8(2, 2, 25, 1, &packets);
        // VP8's first byte marks an interframe with bit 0, so 0 is a key frame.
        assert_eq!(
            read_echo_timeline(&registry, bytes, "video/ogg"),
            [
                (0, Some(40_000), 0, true),
                (40_000, Some(40_000), 1, false),
                (80_000, Some(40_000), 0, true),
            ]
        );
    }

    #[test]
    fn reports_a_file_without_a_video_stream() {
        let mut writer = ogg::PacketWriter::new(Vec::new());
        writer
            .write_packet(
                b"\x01vorbis".to_vec().into_boxed_slice(),
                1,
                ogg::PacketWriteEndInfo::EndStream,
                0,
            )
            .unwrap();
        let registry = create_codec_registry(&[register_ogg_video_demuxer]);
        let limits = create_video_stream_limits();
        let failure = open_video_stream(
            &registry,
            writer.into_inner().into(),
            "video/ogg",
            &limits,
            None,
        )
        .err();
        assert_eq!(
            failure.map(|failure| failure.reason),
            Some(VideoStreamFailureReason::NoVideoTrack)
        );
    }
}
