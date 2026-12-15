//! flight-compiler: rust-only

#![cfg(all(feature = "vp9", feature = "mp4", feature = "webm"))]

use flight_host_video_codecs::*;
use flight_video_codec::*;

use crate::video_media::*;

fn create_vp9_registry() -> VideoCodecRegistry {
    #[allow(unused_mut)]
    let mut registers: Vec<fn(&mut VideoCodecRegistry)> = vec![
        register_ivf_video_demuxer,
        register_mp4_video_demuxer,
        register_webm_video_demuxer,
        register_vp9_video_packet_decoder,
    ];
    return create_codec_registry(&registers);
}

mod register_vp9_video_packet_decoder {
    use super::*;

    #[test]
    fn registers_under_its_codec() {
        let mut registry = create_video_codec_registry();
        register_vp9_video_packet_decoder(&mut registry);
        assert!(registry.decoders.contains_key(VIDEO_CODEC_VP9));
        assert_eq!(registry.demuxers.len(), 0);
    }

    // Official VP9 vectors, including tiles, intra-only frames, a mid-stream resize, 4:4:4
    // profile 1 and a three-layer SVC stream with scaled references.
    #[test]
    fn matches_the_reference_picture_hashes() {
        verify_vectors(
            &create_vp9_registry(),
            &[
                "vp90-2-02-size-08x08.webm",
                "vp90-2-03-size-196x198.webm",
                "vp90-2-08-tile-4x4.webm",
                "vp90-2-16-intra-only.webm",
                "vp90-2-21-resize_inter_320x180_5_1-2.webm",
                "vp90-2-22-svc_1280x720_3.ivf",
                "vp91-2-04-yuv444.webm",
            ],
        );
    }

    #[test]
    fn decodes_the_same_pictures_from_mp4() {
        let Some((bytes, expected)) = read_video_vector("vp90-2-02-size-08x08.webm") else {
            return;
        };
        let registry = create_vp9_registry();
        let limits = create_video_stream_limits();
        let mut demuxer = (registry.demuxers["video/webm"])(bytes.into(), &limits).unwrap();
        let mut packets = Vec::new();
        while let Some(packet) = demuxer.read_video_packet().unwrap() {
            packets.push(packet);
        }
        let muxed: Vec<_> = packets
            .iter()
            .map(|packet| MuxedPacket {
                data: &packet.data,
                is_keyframe: packet.is_keyframe,
                ticks: packet.timestamp_us as u64 / 1_000,
            })
            .collect();
        let mp4 = write_mp4(b"vp09", 8, 8, 1_000, &muxed, None);
        assert_eq!(
            read_picture_md5s(&registry, mp4, "video/mp4").unwrap(),
            expected
        );
    }

    #[test]
    fn refuses_a_ten_bit_stream_as_an_unsupported_pixel_format() {
        let Some((bytes, _)) = read_video_vector("vp92-2-20-10bit-yuv420.webm") else {
            return;
        };
        let failure = read_picture_md5s(&create_vp9_registry(), bytes, "video/webm").unwrap_err();
        assert_eq!(
            failure.reason,
            VideoStreamFailureReason::UnsupportedPixelFormat
        );
    }
}
