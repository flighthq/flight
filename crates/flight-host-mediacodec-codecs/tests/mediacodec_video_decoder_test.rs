use std::sync::Arc;

use flight_host_mediacodec_codecs::{
    create_mediacodec_video_stream_codec_registration, register_mediacodec_video_packet_decoders,
};
use flight_video_codec::*;

use crate::support::*;

// An avcC record with one SPS and one PPS and 4-byte NAL lengths.
const AVCC: &[u8] = &[
    1, 0x42, 0, 0x1e, 0xff, 0xe1, 0, 4, 0x67, 0x42, 0, 0x1e, 1, 0, 2, 0x68, 0xce,
];

fn create_scenario(color_format: i32) -> FakeScenario {
    return FakeScenario {
        buffer_height: 18,
        buffer_width: 32,
        busy_inputs: 0,
        color_format,
        color_range: None,
        color_standard: None,
        crop: None,
        mime_types: vec!["video/avc", "video/hevc"],
        slice_height: None,
        stride: None,
    };
}

// Three length-prefixed access units at 40 ms steps, the middle one with no stated duration.
fn create_packets() -> Vec<(i64, Option<u64>, Vec<u8>)> {
    return (0..3)
        .map(|index| {
            let unit = [0x65, 0x88, index as u8];
            let mut sample = (unit.len() as u32).to_be_bytes().to_vec();
            sample.extend_from_slice(&unit);
            let duration = (index != 1).then_some(40_000);
            return (index * 40_000, duration, sample);
        })
        .collect();
}

// Decodes `packets` on one avc1 track of `width` x `height` through the scripted device.
fn decode_pictures(
    scenario: FakeScenario,
    width: usize,
    height: usize,
) -> Result<Vec<VideoPicture>, VideoStreamFailure> {
    let api = create_fake_mediacodec_api(scenario);
    let mut registry = create_video_codec_registry();
    register_mediacodec_video_packet_decoders(&api, &mut registry);
    register_test_demuxer(
        &mut registry,
        "avc1",
        AVCC.to_vec(),
        width,
        height,
        create_packets(),
    );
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

// The planes picture `index` must carry for a visible `width` x `height`.
fn get_expected_planes(index: usize, width: usize, height: usize) -> [Vec<u8>; 3] {
    let plane = |plane: usize, width: usize, height: usize| {
        let mut bytes = Vec::new();
        for y in 0..height {
            for x in 0..width {
                bytes.push(get_fake_sample(index, plane, x, y));
            }
        }
        return bytes;
    };
    let (chroma_width, chroma_height) = (width.div_ceil(2), height.div_ceil(2));
    return [
        plane(0, width, height),
        plane(1, chroma_width, chroma_height),
        plane(2, chroma_width, chroma_height),
    ];
}

fn verify_pictures(pictures: &[VideoPicture], width: usize, height: usize) {
    assert_eq!(pictures.len(), 3);
    for (index, picture) in pictures.iter().enumerate() {
        assert_eq!((picture.width, picture.height), (width, height));
        let [y, u, v] = get_expected_planes(index, width, height);
        assert!(*picture.y == *y, "picture {index} luma");
        assert!(*picture.u == *u, "picture {index} U");
        assert!(*picture.v == *v, "picture {index} V");
        assert_eq!(picture.timestamp_us, index as i64 * 40_000);
    }
}

mod create_mediacodec_video_stream_codec_registration {
    use super::*;

    #[cfg(not(target_os = "android"))]
    #[test]
    fn returns_none_where_the_platform_library_is_absent() {
        assert!(create_mediacodec_video_stream_codec_registration().is_none());
    }
}

mod register_mediacodec_video_packet_decoders {
    use super::*;

    // Semi-planar output inside a larger buffer: a 48-byte stride, 32-row slice height and a crop
    // at (2, 2). The visible 30 x 15 region comes back as I420, in order, with each packet's own
    // time and duration; every buffer is returned and the codec is stopped and deleted.
    #[test]
    fn reads_semi_planar_output_through_stride_slice_height_and_crop() {
        let mut scenario = create_scenario(21);
        scenario.buffer_width = 40;
        scenario.buffer_height = 24;
        scenario.stride = Some(48);
        scenario.slice_height = Some(32);
        scenario.crop = Some([2, 2, 31, 16]);
        let pictures = decode_pictures(scenario, 40, 24).unwrap();
        verify_pictures(&pictures, 30, 15);
        assert_eq!(
            pictures
                .iter()
                .map(|picture| picture.duration_us)
                .collect::<Vec<_>>(),
            vec![Some(40_000), None, Some(40_000)]
        );
        assert_eq!(pictures[0].color_matrix, VideoColorMatrix::Bt601);
        assert_eq!(pictures[0].color_range, VideoColorRange::Limited);

        let log = get_fake_log();
        assert_eq!(log.configured["mime"], "video/avc");
        assert_eq!(
            (
                log.configured["width"].as_str(),
                log.configured["height"].as_str()
            ),
            ("40", "24")
        );
        // Parameter sets first as codec config, then each access unit as Annex B, then the end.
        assert_eq!(
            log.inputs[0],
            (
                vec![0, 0, 0, 1, 0x67, 0x42, 0, 0x1e, 0, 0, 0, 1, 0x68, 0xce],
                0,
                2
            )
        );
        for index in 0..3 {
            assert_eq!(
                log.inputs[1 + index],
                (
                    vec![0, 0, 0, 1, 0x65, 0x88, index as u8],
                    index as u64 * 40_000,
                    0
                )
            );
        }
        assert_eq!(log.inputs[4], (vec![], 0, 4));
        assert_eq!(log.inputs.len(), 5);
        assert_eq!(log.released, 4);
        assert!(log.stopped && log.deleted);
        assert_eq!(log.live_formats, 0);
    }

    // Planar output with the full-range BT.709 description signalled.
    #[test]
    fn reads_planar_output_and_its_signalled_colour() {
        let mut scenario = create_scenario(19);
        scenario.color_standard = Some(1);
        scenario.color_range = Some(1);
        let pictures = decode_pictures(scenario, 32, 18).unwrap();
        verify_pictures(&pictures, 32, 18);
        assert_eq!(pictures[0].color_matrix, VideoColorMatrix::Bt709);
        assert_eq!(pictures[0].color_range, VideoColorRange::Full);
    }

    // While every input buffer is busy the decoder drains output and tries again.
    #[test]
    fn waits_out_busy_input_buffers() {
        let mut scenario = create_scenario(21);
        scenario.busy_inputs = 3;
        let pictures = decode_pictures(scenario, 32, 18).unwrap();
        verify_pictures(&pictures, 32, 18);
    }

    #[test]
    fn refuses_a_vendor_output_layout() {
        let error = decode_pictures(create_scenario(0x7f42_0888), 32, 18).unwrap_err();
        assert_eq!(
            error.reason,
            VideoStreamFailureReason::UnsupportedPixelFormat
        );
        let log = get_fake_log();
        assert!(log.stopped && log.deleted);
        assert_eq!(log.live_formats, 0);
    }

    #[test]
    fn reports_a_device_without_the_decoder() {
        let mut scenario = create_scenario(21);
        scenario.mime_types.clear();
        let error = decode_pictures(scenario, 32, 18).unwrap_err();
        assert_eq!(error.reason, VideoStreamFailureReason::UnsupportedCodec);
    }

    #[test]
    fn registers_both_codec_keys() {
        let api = create_fake_mediacodec_api(create_scenario(21));
        let mut registry = create_video_codec_registry();
        register_mediacodec_video_packet_decoders(&api, &mut registry);
        assert!(registry.decoders.contains_key("avc1"));
        assert!(registry.decoders.contains_key("hvc1"));
        assert!(registry.demuxers.is_empty());
    }
}
