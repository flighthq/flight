//! flight-compiler: rust-only

#![cfg(all(feature = "vp8", feature = "mp4", feature = "webm"))]

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

fn create_vp8_registry() -> VideoCodecRegistry {
    #[allow(unused_mut)]
    let mut registers: Vec<fn(&mut VideoCodecRegistry)> = vec![
        register_ivf_video_demuxer,
        register_mp4_video_demuxer,
        register_webm_video_demuxer,
        register_vp8_video_packet_decoder,
    ];
    #[cfg(feature = "ogg")]
    registers.push(register_ogg_video_demuxer);
    return create_codec_registry(&registers);
}

mod register_vp8_video_packet_decoder {
    use super::*;

    #[test]
    fn registers_under_its_codec() {
        let mut registry = create_video_codec_registry();
        register_vp8_video_packet_decoder(&mut registry);
        assert!(registry.decoders.contains_key(VIDEO_CODEC_VP8));
        assert_eq!(registry.demuxers.len(), 0);
    }

    #[test]
    fn matches_the_reference_picture_hashes() {
        verify_vectors(
            &create_vp8_registry(),
            &[
                "vp80-00-comprehensive-001.ivf",
                "vp80-00-comprehensive-003.ivf",
                "vp80-00-comprehensive-008.ivf",
                "vp80-00-comprehensive-016.ivf",
                "vp80-00-comprehensive-017.ivf",
            ],
        );
    }

    // The same compressed frames re-wrapped in each container decode to the same pictures.
    #[test]
    fn decodes_the_same_pictures_from_every_container() {
        let Some((bytes, expected)) = read_video_vector("vp80-00-comprehensive-001.ivf") else {
            return;
        };
        let packets = read_ivf_packets(&bytes);
        let muxed = mux_ivf_packets(&packets);
        let registry = create_vp8_registry();
        let webm = write_webm("V_VP8", 176, 144, &muxed);
        assert_eq!(
            read_picture_md5s(&registry, webm, "video/webm").unwrap(),
            expected
        );
        let mp4 = write_mp4(b"vp08", 176, 144, 30, &muxed, None);
        assert_eq!(
            read_picture_md5s(&registry, mp4, "video/mp4").unwrap(),
            expected
        );
        #[cfg(feature = "ogg")]
        {
            let ogg = write_ogg_vp8(176, 144, 30, 1, &muxed);
            assert_eq!(
                read_picture_md5s(&registry, ogg, "video/ogg").unwrap(),
                expected
            );
        }
    }

    #[test]
    fn converts_pictures_to_timed_rgba_frames() {
        let Some((bytes, _)) = read_video_vector("vp80-00-comprehensive-001.ivf") else {
            return;
        };
        let registry = create_vp8_registry();
        let limits = create_video_stream_limits();
        let mut stream =
            open_video_stream(&registry, bytes.into(), "video/x-ivf", &limits, None).unwrap();
        let first = read_video_stream_frame(&mut stream, None).unwrap().unwrap();
        let second = read_video_stream_frame(&mut stream, None).unwrap().unwrap();
        assert_eq!((first.width, first.height), (176, 144));
        assert_eq!(first.data.len(), 176 * 144 * 4);
        assert!(first.data.chunks(4).all(|pixel| pixel[3] == 255));
        assert_eq!(first.timestamp_us, 0);
        assert!(second.timestamp_us > first.timestamp_us);
        assert_eq!(
            first.duration_us,
            Some((second.timestamp_us - first.timestamp_us) as u64)
        );
    }
}
