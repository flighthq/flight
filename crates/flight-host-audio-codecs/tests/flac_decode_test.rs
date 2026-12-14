#![cfg(feature = "flac")]

use flight_audio::get_audio_decode_slot;
use flight_host_audio_codecs::*;
use flight_stream::create_abort_controller;
use rusty_flac::Encoder;

use crate::support::*;

fn stereo_flac() -> Vec<u8> {
    let left = [-32_768, 0, 16_384, -1].repeat(64);
    let right = [32_767, -16_384, 0, 1].repeat(64);
    let mut encoder = Encoder::new(48_000, 2, 16).unwrap();
    encoder.push_planar(&[&left, &right]).unwrap();
    return encoder.finish();
}

#[test]
fn decodes_flac_through_the_shared_audio_slot() {
    let host = create_default_host();
    let capabilities = get_audio_codecs_host_decode_capabilities(&host);
    let slot = get_audio_decode_slot(capabilities, "audio/x-flac").unwrap();
    let input = stereo_flac();
    let decoded = block_on((slot.decode)(
        create_byte_handle(&input),
        create_abort_controller().signal,
    ))
    .unwrap();

    assert_eq!(read_layout(&decoded), (2, 48_000.0, 256));
    assert_eq!(
        read_channel(&decoded, 0),
        [-1.0, 0.0, 0.5, -1.0 / 32_768.0].repeat(64),
    );
    assert_eq!(
        read_channel(&decoded, 1),
        [32_767.0 / 32_768.0, -0.5, 0.0, 1.0 / 32_768.0].repeat(64),
    );
}

#[test]
fn bounds_flac_even_when_the_stream_omits_its_sample_count() {
    let host = create_audio_codecs_host(Some(&AudioCodecsHostOptions {
        max_decoded_samples: 511,
        ..create_audio_codecs_host_options()
    }))
    .unwrap();
    let mut input = stereo_flac();
    for unknown_count in [false, true] {
        if unknown_count {
            // The low 36 bits of the STREAMINFO word beginning at byte 18 are the frame count.
            input[21] &= 0xf0;
            input[22..26].fill(0);
        }
        assert_reason(
            &explain_audio_codecs_host_decode(&host, &input, "audio/flac", None),
            AudioCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
        );
    }
}

#[test]
fn distinguishes_truncated_metadata_and_a_bad_frame_checksum() {
    let host = create_default_host();
    assert_reason(
        &explain_audio_codecs_host_decode(&host, b"fLaC", "audio/flac", None),
        AudioCodecsHostDecodeExplanationReason::TruncatedInput,
    );

    let mut input = stereo_flac();
    *input.last_mut().unwrap() ^= 1;
    assert_reason(
        &explain_audio_codecs_host_decode(&host, &input, "audio/flac", None),
        AudioCodecsHostDecodeExplanationReason::MalformedInput,
    );
}
