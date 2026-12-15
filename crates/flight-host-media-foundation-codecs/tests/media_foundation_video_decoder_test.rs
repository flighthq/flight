use std::sync::Arc;

use flight_host_media_foundation_codecs::*;
use flight_video_codec::*;

use crate::support::*;

// Every picture's I420 md5 and timestamp, read through the stream registry.
fn decode_md5s(
    api: &MediaFoundationApi,
    codec: &str,
    codec_private: Vec<u8>,
    packets: Vec<Vec<u8>>,
) -> Result<Vec<(String, i64)>, VideoStreamFailure> {
    let mut registry = create_video_codec_registry();
    register_media_foundation_video_packet_decoders(api, &mut registry);
    register_test_elementary_demuxer(&mut registry, codec, codec_private, packets);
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
        assert_eq!((picture.width, picture.height), (320, 240));
        let mut context = md5::Context::new();
        context.consume(&picture.y);
        context.consume(&picture.u);
        context.consume(&picture.v);
        pictures.push((format!("{:x}", context.finalize()), picture.timestamp_us));
    }
    return Ok(pictures);
}

fn join_annexb(units: &[&[u8]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for unit in units {
        bytes.extend_from_slice(&[0, 0, 0, 1]);
        bytes.extend_from_slice(unit);
    }
    return bytes;
}

fn join_length_prefixed(units: &[&[u8]]) -> Vec<u8> {
    let mut bytes = Vec::new();
    for unit in units {
        bytes.extend_from_slice(&(unit.len() as u32).to_be_bytes());
        bytes.extend_from_slice(unit);
    }
    return bytes;
}

fn verify_reference_pictures(actual: &[(String, i64)], expected: &[String]) {
    assert_eq!(actual.len(), expected.len(), "picture count");
    let first_mismatch = actual
        .iter()
        .zip(expected)
        .position(|((md5, _), expected)| md5 != expected);
    assert_eq!(first_mismatch, None, "first mismatched picture");
    assert!(
        actual
            .iter()
            .enumerate()
            .all(|(index, (_, timestamp))| *timestamp == index as i64 * 40_000),
        "pictures come out in presentation order on the 25 fps clock"
    );
}

mod create_media_foundation_video_stream_codec_registration {
    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn returns_none_off_windows() {
        assert!(create_media_foundation_video_stream_codec_registration().is_none());
    }

    // The registration adds exactly the two codec keys, the same ones direct registration adds.
    #[test]
    fn adds_both_codec_keys_when_media_foundation_loads() {
        if load_test_media_foundation().is_none() {
            return;
        }
        let registration = create_media_foundation_video_stream_codec_registration().unwrap();
        let mut registry = create_video_codec_registry();
        registration(&mut registry);
        assert!(registry.decoders.contains_key("avc1"));
        assert!(registry.decoders.contains_key("hvc1"));
        assert!(registry.demuxers.is_empty());
    }
}

mod register_media_foundation_video_packet_decoders {
    use super::*;

    // A Main-profile H.264 reference stream decodes picture for picture to the reference I420 md5
    // list, both as Annex B access units and as MP4-style length-prefixed samples with avcC.
    #[test]
    fn decodes_h264_to_the_reference_picture_hashes() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        let Some((bytes, expected)) = read_reference_stream("test-25fps.h264") else {
            return;
        };
        let units = split_annexb_nal_units(&bytes);
        let access_units = group_access_units(&units, false);
        let annexb: Vec<Vec<u8>> = access_units
            .iter()
            .map(|units| join_annexb(units))
            .collect();
        verify_reference_pictures(
            &decode_md5s(&api, "avc1", vec![], annexb).unwrap(),
            &expected,
        );

        let sps: Vec<&[u8]> = units
            .iter()
            .copied()
            .filter(|unit| unit[0] & 0x1f == 7)
            .collect();
        let pps: Vec<&[u8]> = units
            .iter()
            .copied()
            .filter(|unit| unit[0] & 0x1f == 8)
            .collect();
        let mut avcc = vec![1, sps[0][1], sps[0][2], sps[0][3], 0xff, 0xe0 | 1];
        avcc.extend_from_slice(&(sps[0].len() as u16).to_be_bytes());
        avcc.extend_from_slice(sps[0]);
        avcc.push(1);
        avcc.extend_from_slice(&(pps[0].len() as u16).to_be_bytes());
        avcc.extend_from_slice(pps[0]);
        let samples: Vec<Vec<u8>> = access_units
            .iter()
            .map(|units| {
                let slices: Vec<&[u8]> = units
                    .iter()
                    .copied()
                    .filter(|unit| !matches!(unit[0] & 0x1f, 7..=9))
                    .collect();
                join_length_prefixed(&slices)
            })
            .collect();
        verify_reference_pictures(
            &decode_md5s(&api, "avc1", avcc, samples).unwrap(),
            &expected,
        );
    }

    // H.265 needs a decoder Windows does not ship by default (the HEVC Video Extensions); without
    // one the test reports the missing codec and stops.
    #[test]
    fn decodes_h265_to_the_reference_picture_hashes() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        let codec = explain_media_foundation_codec(&api, "hvc1");
        if codec != MediaFoundationCodecExplanationReason::Ready {
            eprintln!("skipping: no H.265 decoder is installed ({codec:?})");
            return;
        }
        let Some((bytes, expected)) = read_reference_stream("test-25fps.hevc") else {
            return;
        };
        let units = split_annexb_nal_units(&bytes);
        let access_units = group_access_units(&units, true);
        let annexb: Vec<Vec<u8>> = access_units
            .iter()
            .map(|units| join_annexb(units))
            .collect();
        verify_reference_pictures(
            &decode_md5s(&api, "hvc1", vec![], annexb).unwrap(),
            &expected,
        );

        let mut hvcc = vec![1];
        hvcc.extend_from_slice(&[0; 20]);
        hvcc.push(0x03);
        let kinds = [32u8, 33, 34];
        hvcc.push(kinds.len() as u8);
        for kind in kinds {
            let sets: Vec<&[u8]> = units
                .iter()
                .copied()
                .filter(|unit| (unit[0] >> 1) & 0x3f == kind)
                .take(1)
                .collect();
            hvcc.push(kind);
            hvcc.extend_from_slice(&(sets.len() as u16).to_be_bytes());
            for set in sets {
                hvcc.extend_from_slice(&(set.len() as u16).to_be_bytes());
                hvcc.extend_from_slice(set);
            }
        }
        let samples: Vec<Vec<u8>> = access_units
            .iter()
            .map(|units| {
                let slices: Vec<&[u8]> = units
                    .iter()
                    .copied()
                    .filter(|unit| !matches!((unit[0] >> 1) & 0x3f, 32..=35))
                    .collect();
                join_length_prefixed(&slices)
            })
            .collect();
        verify_reference_pictures(
            &decode_md5s(&api, "hvc1", hvcc, samples).unwrap(),
            &expected,
        );
    }

    #[test]
    fn registers_both_codec_keys() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        let mut registry = create_video_codec_registry();
        flight_host_media_foundation_codecs::register_media_foundation_video_packet_decoders(
            &api,
            &mut registry,
        );
        assert!(registry.decoders.contains_key("avc1"));
        assert!(registry.decoders.contains_key("hvc1"));
        assert!(registry.demuxers.is_empty());
    }

    // Garbage in place of H.264 is reported as a decoder failure rather than hanging or panicking.
    #[test]
    fn reports_undecodable_input() {
        let Some(api) = load_test_media_foundation() else {
            return;
        };
        let packets = vec![vec![0, 0, 0, 1, 0x65, 0xff, 0x00, 0x13]; 3];
        let result = decode_md5s(&api, "avc1", vec![], packets);
        assert!(
            matches!(&result, Ok(pictures) if pictures.is_empty()) || result.is_err(),
            "{result:?}"
        );
    }
}
