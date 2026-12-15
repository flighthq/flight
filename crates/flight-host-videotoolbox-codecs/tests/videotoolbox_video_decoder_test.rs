use std::sync::Arc;

use flight_host_videotoolbox_codecs::{
    create_videotoolbox_video_stream_codec_registration,
    register_videotoolbox_video_packet_decoders,
};
use flight_video_codec::*;

use crate::support::*;

// An avcC record with one SPS and one PPS and 4-byte NAL lengths.
const AVCC: &[u8] = &[
    1, 0x42, 0, 0x1e, 0xff, 0xe1, 0, 4, 0x67, 0x42, 0, 0x1e, 1, 0, 2, 0x68, 0xce,
];

fn create_scenario(pixel_format: &[u8; 4]) -> FakeScenario {
    return FakeScenario {
        fail_decode: false,
        height: 17,
        matrix_709: false,
        pixel_format: u32::from_be_bytes(*pixel_format),
        row_padding: 12,
        width: 30,
    };
}

// Four length-prefixed samples in decode order with B-frame timing: presentation times 0, 120,
// 40 and 80 ms. Each sample's last byte is its decode index, which seeds its picture.
fn create_packets() -> Vec<(i64, Option<u64>, Vec<u8>)> {
    return [0, 120_000, 40_000, 80_000]
        .iter()
        .enumerate()
        .map(|(index, timestamp)| {
            let unit = [0x65, 0x88, index as u8];
            let mut sample = (unit.len() as u32).to_be_bytes().to_vec();
            sample.extend_from_slice(&unit);
            let duration = (index != 2).then_some(40_000);
            return (*timestamp, duration, sample);
        })
        .collect();
}

fn decode_pictures(
    scenario: FakeScenario,
    codec: &str,
    codec_private: Vec<u8>,
) -> Result<Vec<VideoPicture>, VideoStreamFailure> {
    let api = create_fake_videotoolbox_api(scenario);
    let mut registry = create_video_codec_registry();
    register_videotoolbox_video_packet_decoders(&api, &mut registry);
    register_test_demuxer(&mut registry, codec, codec_private, create_packets());
    let limits = create_video_stream_limits();
    let mut stream = open_video_stream(
        &registry,
        Arc::from([0u8]),
        "video/x-test-es",
        &limits,
        None,
    )?;
    let mut pictures = Vec::new();
    while let Some(picture) = read_video_stream_picture(&mut stream, None)? {
        pictures.push(picture);
    }
    return Ok(pictures);
}

// Pictures in presentation order, each carrying the planes of the sample with its timestamp.
fn verify_pictures(pictures: &[VideoPicture]) {
    let (width, height) = (30, 17);
    let (chroma_width, chroma_height) = (15, 9);
    let plane = |seed: u8, plane: usize, columns: usize, rows: usize| {
        let mut bytes = Vec::new();
        for y in 0..rows {
            for x in 0..columns {
                bytes.push(get_fake_sample(seed, plane, x, y));
            }
        }
        return bytes;
    };
    assert_eq!(
        pictures
            .iter()
            .map(|picture| picture.timestamp_us)
            .collect::<Vec<_>>(),
        vec![0, 40_000, 80_000, 120_000]
    );
    for (picture, seed) in pictures.iter().zip([0u8, 2, 3, 1]) {
        assert_eq!((picture.width, picture.height), (width, height));
        assert!(
            *picture.y == *plane(seed, 0, width, height),
            "luma of {seed}"
        );
        assert!(
            *picture.u == *plane(seed, 1, chroma_width, chroma_height),
            "Cb of {seed}"
        );
        assert!(
            *picture.v == *plane(seed, 2, chroma_width, chroma_height),
            "Cr of {seed}"
        );
    }
}

mod create_videotoolbox_video_stream_codec_registration {
    use super::*;

    #[cfg(not(target_vendor = "apple"))]
    #[test]
    fn returns_none_where_the_platform_library_is_absent() {
        assert!(create_videotoolbox_video_stream_codec_registration().is_none());
    }
}

mod register_videotoolbox_video_packet_decoders {
    use super::*;

    // Video-range bi-planar pictures with padded rows: the session is built from the avcC
    // parameter sets with 4-byte lengths, asked for '420v', fed each sample unchanged with
    // temporal processing, and its pictures come back in presentation order with their own
    // durations. Every framework object is released and the session invalidated.
    #[test]
    fn reads_biplanar_pictures_in_presentation_order() {
        let pictures = decode_pictures(create_scenario(b"420v"), "avc1", AVCC.to_vec()).unwrap();
        verify_pictures(&pictures);
        assert_eq!(
            pictures
                .iter()
                .map(|picture| picture.duration_us)
                .collect::<Vec<_>>(),
            vec![Some(40_000), None, Some(40_000), Some(40_000)]
        );
        assert_eq!(pictures[0].color_range, VideoColorRange::Limited);
        assert_eq!(pictures[0].color_matrix, VideoColorMatrix::Bt601);

        let log = get_fake_log();
        assert_eq!(log.hevc, Some(false));
        assert_eq!(
            log.parameter_sets,
            vec![vec![0x67, 0x42, 0, 0x1e], vec![0x68, 0xce]]
        );
        assert_eq!(log.length_size, 4);
        assert_eq!(
            log.requested_pixel_format,
            Some(i32::from_be_bytes(*b"420v"))
        );
        let packets = create_packets();
        assert_eq!(log.samples.len(), 4);
        for ((bytes, timestamp), (expected_time, _, expected)) in log.samples.iter().zip(&packets) {
            assert_eq!((bytes, timestamp), (expected, expected_time));
        }
        assert!(log.decode_flags.iter().all(|flags| *flags == 1 << 3));
        assert!(log.invalidated);
        assert_eq!(log.live_objects, 0);
    }

    // Full-range bi-planar output reports full range; planar output with the BT.709 attachment
    // reports BT.709.
    #[test]
    fn reads_full_range_and_planar_pictures_with_their_signalled_colour() {
        let pictures = decode_pictures(create_scenario(b"420f"), "avc1", AVCC.to_vec()).unwrap();
        verify_pictures(&pictures);
        assert_eq!(pictures[0].color_range, VideoColorRange::Full);

        let mut scenario = create_scenario(b"y420");
        scenario.matrix_709 = true;
        let pictures = decode_pictures(scenario, "avc1", AVCC.to_vec()).unwrap();
        verify_pictures(&pictures);
        assert_eq!(pictures[0].color_matrix, VideoColorMatrix::Bt709);
        assert_eq!(pictures[0].color_range, VideoColorRange::Limited);
    }

    // An hvcC record's VPS, SPS and PPS reach the HEVC session builder in order.
    #[test]
    fn builds_hevc_sessions_from_every_parameter_set() {
        let mut hvcc = vec![1];
        hvcc.extend_from_slice(&[0; 20]);
        hvcc.push(0x03);
        hvcc.push(3);
        for (kind, set) in [
            (32u8, vec![0x40, 0x01, 0x0c]),
            (33, vec![0x42, 0x01, 0x01]),
            (34, vec![0x44, 0x01]),
        ] {
            hvcc.push(kind);
            hvcc.extend_from_slice(&1u16.to_be_bytes());
            hvcc.extend_from_slice(&(set.len() as u16).to_be_bytes());
            hvcc.extend_from_slice(&set);
        }
        decode_pictures(create_scenario(b"420v"), "hvc1", hvcc).unwrap();
        let log = get_fake_log();
        assert_eq!(log.hevc, Some(true));
        assert_eq!(
            log.parameter_sets,
            vec![
                vec![0x40, 0x01, 0x0c],
                vec![0x42, 0x01, 0x01],
                vec![0x44, 0x01]
            ]
        );
    }

    #[test]
    fn refuses_tracks_without_a_decoder_configuration() {
        let error = decode_pictures(create_scenario(b"420v"), "avc1", vec![]).unwrap_err();
        assert_eq!(error.reason, VideoStreamFailureReason::UnsupportedCodec);
    }

    #[test]
    fn refuses_pixel_formats_other_than_8_bit_4_2_0() {
        let error = decode_pictures(create_scenario(b"BGRA"), "avc1", AVCC.to_vec()).unwrap_err();
        assert_eq!(
            error.reason,
            VideoStreamFailureReason::UnsupportedPixelFormat
        );
        assert_eq!(get_fake_log().live_objects, 0);
    }

    #[test]
    fn reports_a_picture_the_session_failed_to_decode() {
        let mut scenario = create_scenario(b"420v");
        scenario.fail_decode = true;
        let error = decode_pictures(scenario, "avc1", AVCC.to_vec()).unwrap_err();
        assert_eq!(error.reason, VideoStreamFailureReason::DecoderFailed);
        assert_eq!(get_fake_log().live_objects, 0);
    }

    #[test]
    fn registers_both_codec_keys() {
        let api = create_fake_videotoolbox_api(create_scenario(b"420v"));
        let mut registry = create_video_codec_registry();
        register_videotoolbox_video_packet_decoders(&api, &mut registry);
        assert!(registry.decoders.contains_key("avc1"));
        assert!(registry.decoders.contains_key("hvc1"));
        assert!(registry.demuxers.is_empty());
    }
}
