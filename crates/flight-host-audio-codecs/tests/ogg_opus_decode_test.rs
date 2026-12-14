#![cfg(feature = "opus")]

use flight_audio::get_audio_decode_slot;
use flight_host_audio_codecs::*;
use flight_stream::create_abort_controller;
use opus_pure::{Application, MAX_PACKET_BYTES, OggOpusWriter, OpusEncoder, OpusHead};

use crate::support::*;

const AUDIBLE_FRAMES: u32 = 1_337;

fn stereo_ogg_opus() -> Vec<u8> {
    let mut encoder = OpusEncoder::new(48_000, 2, Application::Audio).unwrap();
    let head = OpusHead::for_encoder(&encoder, 48_000);
    let last_duration = u32::from(head.pre_skip) + AUDIBLE_FRAMES - 960;
    assert!(last_duration < 960);
    let mut writer = OggOpusWriter::new(Vec::new(), head).unwrap();
    let input = [0.0; 960 * 2];
    let mut packet = vec![0; MAX_PACKET_BYTES];
    let first = encoder.encode(&input, 960, &mut packet).unwrap();
    writer.write_packet(&packet[..first]).unwrap();
    let last = encoder.encode(&input, 960, &mut packet).unwrap();
    writer
        .write_packet_with_duration(&packet[..last], last_duration)
        .unwrap();
    return writer.finish().unwrap();
}

#[test]
fn trims_the_opus_stream_through_the_existing_ogg_capability() {
    let host = create_default_host();
    let capabilities = get_audio_codecs_host_decode_capabilities(&host);
    let slot = get_audio_decode_slot(capabilities, "audio/ogg; codecs=opus").unwrap();
    let decoded = block_on((slot.decode)(
        create_byte_handle(&stereo_ogg_opus()),
        create_abort_controller().signal,
    ))
    .unwrap();
    assert_eq!(read_layout(&decoded), (2, 48_000.0, AUDIBLE_FRAMES as usize));
    assert!(
        read_channel(&decoded, 0)
            .into_iter()
            .all(|sample| sample.abs() < 0.001)
    );
}

#[test]
fn rejects_a_trimmed_opus_stream_which_exceeds_the_sample_budget() {
    let host = create_audio_codecs_host(Some(&AudioCodecsHostOptions {
        max_decoded_samples: AUDIBLE_FRAMES as usize * 2 - 1,
        ..create_audio_codecs_host_options()
    }))
    .unwrap();
    let explanation = explain_audio_codecs_host_decode(&host, &stereo_ogg_opus(), "audio/ogg", None);
    assert_reason(
        &explanation,
        AudioCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
    );
}
