//! flight-compiler: rust-only

#![cfg(all(
    feature = "av1",
    feature = "mp4",
    feature = "webm",
    not(target_arch = "wasm32")
))]

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

fn create_av1_registry() -> VideoCodecRegistry {
    #[allow(unused_mut)]
    let mut registers: Vec<fn(&mut VideoCodecRegistry)> = vec![
        register_ivf_video_demuxer,
        register_mp4_video_demuxer,
        register_webm_video_demuxer,
        register_av1_video_packet_decoder,
    ];
    return create_codec_registry(&registers);
}

mod register_av1_video_packet_decoder {
    use super::*;

    #[test]
    fn registers_under_its_codec() {
        let mut registry = create_video_codec_registry();
        register_av1_video_packet_decoder(&mut registry);
        assert!(registry.decoders.contains_key(VIDEO_CODEC_AV1));
        assert_eq!(registry.demuxers.len(), 0);
    }

    // Official AV1 vectors, each checked picture by picture against its I420 md5 list; sizeup is
    // a Matroska file whose frame size grows mid-stream, film grain is applied as the list expects.
    #[test]
    fn matches_the_reference_picture_hashes() {
        verify_vectors(
            &create_av1_registry(),
            &[
                "av1-1-b8-01-size-16x16.ivf",
                "av1-1-b8-01-size-66x66.ivf",
                "av1-1-b8-03-sizeup.mkv",
                "av1-1-b8-04-cdfupdate.ivf",
                "av1-1-b8-23-film_grain-50.ivf",
            ],
        );
    }

    #[test]
    fn decodes_the_same_pictures_from_mp4_and_webm() {
        let Some((bytes, expected)) = read_video_vector("av1-1-b8-01-size-66x66.ivf") else {
            return;
        };
        let packets = read_ivf_packets(&bytes);
        let muxed = mux_ivf_packets(&packets);
        let registry = create_av1_registry();
        let mp4 = write_mp4(b"av01", 66, 66, 30, &muxed, None);
        assert_eq!(
            read_picture_md5s(&registry, mp4, "video/mp4").unwrap(),
            expected
        );
        let webm = write_webm("V_AV1", 66, 66, &muxed);
        assert_eq!(
            read_picture_md5s(&registry, webm, "video/webm").unwrap(),
            expected
        );
    }

    // The IVF header understates the size, so the limit is met by the decoded picture rather than
    // by the track.
    #[test]
    fn refuses_a_picture_over_the_dimension_limit() {
        let Some((mut bytes, _)) = read_video_vector("av1-1-b8-01-size-66x66.ivf") else {
            return;
        };
        bytes[12..14].copy_from_slice(&16u16.to_le_bytes());
        bytes[14..16].copy_from_slice(&16u16.to_le_bytes());
        let registry = create_av1_registry();
        let mut limits = create_video_stream_limits();
        limits.max_width = 64;
        limits.max_height = 64;
        let mut stream =
            open_video_stream(&registry, bytes.into(), "video/x-ivf", &limits, None).unwrap();
        let failure = read_video_stream_picture(&mut stream, None).unwrap_err();
        assert_ne!(failure.reason, VideoStreamFailureReason::Aborted);
        assert!(matches!(
            failure.reason,
            VideoStreamFailureReason::ResourceLimitExceeded
                | VideoStreamFailureReason::MalformedInput
        ));
    }
}
