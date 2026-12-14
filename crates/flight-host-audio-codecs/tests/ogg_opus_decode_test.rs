#![cfg(feature = "opus")]

use std::sync::Arc;

use flight_audio::get_audio_decode_slot;
use flight_host::ProviderRef;
use flight_host_audio_codecs::*;
use flight_media_mixer::{
    create_software_audio_mixer, create_software_audio_mixer_capabilities,
    mix_software_audio_frames,
};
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

// Encodes planar float PCM at 48 kHz into one Ogg Opus stream whose end granule trims the
// padding of the last packet, so the decoded length equals the input length.
fn encode_ogg_opus(channels: &[Vec<f32>], bitrate: i32, frame_size: usize) -> Vec<u8> {
    let frames = channels[0].len();
    let mut encoder = OpusEncoder::new(48_000, channels.len(), Application::Audio).unwrap();
    encoder.bitrate_bps = bitrate;
    let head = OpusHead::for_encoder(&encoder, 48_000);
    let target = usize::from(head.pre_skip) + frames;
    let packets = target.div_ceil(frame_size);
    let mut writer = OggOpusWriter::new(Vec::new(), head).unwrap();
    let mut input = vec![0.0f32; frame_size * channels.len()];
    let mut packet = vec![0; MAX_PACKET_BYTES];
    for index in 0..packets {
        for (offset, slot) in input.chunks_exact_mut(channels.len()).enumerate() {
            let frame = index * frame_size + offset;
            for (channel, sample) in slot.iter_mut().enumerate() {
                *sample = channels[channel].get(frame).copied().unwrap_or(0.0);
            }
        }
        let length = encoder.encode(&input, frame_size, &mut packet).unwrap();
        if index + 1 == packets {
            let last = (target - index * frame_size) as u32;
            writer
                .write_packet_with_duration(&packet[..length], last)
                .unwrap();
        } else {
            writer.write_packet(&packet[..length]).unwrap();
        }
    }
    return writer.finish().unwrap();
}

// A steady two-tone signal per channel at half scale: 440 Hz and 1 kHz, offset per channel.
fn tone(frames: usize, channel: usize) -> Vec<f32> {
    let low = 440.0 + 220.0 * channel as f32;
    return (0..frames)
        .map(|frame| {
            let time = frame as f32 / 48_000.0;
            return 0.3 * (std::f32::consts::TAU * low * time).sin()
                + 0.2 * (std::f32::consts::TAU * 1_000.0 * time).sin();
        })
        .collect();
}

// Signal-to-noise ratio in dB of `decoded` against `reference`, skipping the codec's start-up
// transient: the first and last 20 ms.
fn rms(samples: &[f32]) -> f64 {
    let sum: f64 = samples
        .iter()
        .map(|&sample| f64::from(sample) * f64::from(sample))
        .sum();
    return (sum / samples.len() as f64).sqrt();
}

fn decode_ogg_opus(input: &[u8]) -> flight_entity::Ref<flight_audio::AudioBuffer> {
    let host = create_default_host();
    let capabilities = get_audio_codecs_host_decode_capabilities(&host);
    let slot = get_audio_decode_slot(capabilities, "audio/ogg").unwrap();
    return block_on((slot.decode)(
        create_byte_handle(input),
        create_abort_controller().signal,
    ))
    .unwrap();
}

fn snr_db(reference: &[f32], decoded: &[f32]) -> f64 {
    let skip = 960;
    let mut signal = 0.0f64;
    let mut noise = 0.0f64;
    for (expected, actual) in reference[skip..reference.len() - skip]
        .iter()
        .zip(&decoded[skip..decoded.len() - skip])
    {
        signal += f64::from(*expected) * f64::from(*expected);
        noise += f64::from(expected - actual) * f64::from(expected - actual);
    }
    return 10.0 * (signal / noise.max(f64::MIN_POSITIVE)).log10();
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
    assert_eq!(
        read_layout(&decoded),
        (2, 48_000.0, AUDIBLE_FRAMES as usize)
    );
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
    let explanation =
        explain_audio_codecs_host_decode(&host, &stereo_ogg_opus(), "audio/ogg", None);
    assert_reason(
        &explanation,
        AudioCodecsHostDecodeExplanationReason::ResourceLimitExceeded,
    );
}

#[test]
fn decodes_mono_and_stereo_within_tolerance_across_bitrates_and_frame_sizes() {
    // Opus is lossy and perceptual, so waveform SNR is a floor per bitrate, not a match. The
    // floors sit about 3 dB under the measured minimum over 2.5, 10, 20 and 60 ms frames, and the
    // level check holds every configuration to within about 3 dB of the input's loudness.
    for (channel_count, bitrate, min_snr_db) in [
        (1usize, 24_000, 9.0),
        (1, 64_000, 29.0),
        (1, 128_000, 44.0),
        (2, 24_000, 0.5),
        (2, 64_000, 4.0),
        (2, 128_000, 28.0),
    ] {
        for frame_size in [120usize, 480, 960, 2880] {
            let channels: Vec<Vec<f32>> = (0..channel_count)
                .map(|channel| tone(24_000, channel))
                .collect();
            let decoded = decode_ogg_opus(&encode_ogg_opus(&channels, bitrate, frame_size));
            let label = format!("{channel_count} ch, {bitrate} bps, {frame_size}-sample frames");
            assert_eq!(
                read_layout(&decoded),
                (channel_count, 48_000.0, 24_000),
                "{label}"
            );
            for (index, reference) in channels.iter().enumerate() {
                let output = read_channel(&decoded, index);
                let snr = snr_db(reference, &output);
                assert!(snr >= min_snr_db, "{label}, channel {index}: {snr:.1} dB");
                let level = rms(&output) / rms(reference);
                assert!(
                    (0.7..=1.4).contains(&level),
                    "{label}, channel {index}: level {level:.2}"
                );
            }
        }
    }
}

#[test]
fn fails_cleanly_on_every_truncation_and_on_corrupted_pages() {
    let host = create_default_host();
    let channels = vec![tone(9_600, 0), tone(9_600, 1)];
    let input = encode_ogg_opus(&channels, 64_000, 960);
    for cut in (0..input.len()).step_by(5) {
        let reason =
            explain_audio_codecs_host_decode(&host, &input[..cut], "audio/ogg", None).reason;
        assert!(
            matches!(
                reason,
                AudioCodecsHostDecodeExplanationReason::EmptyInput
                    | AudioCodecsHostDecodeExplanationReason::TruncatedInput
                    | AudioCodecsHostDecodeExplanationReason::MalformedInput
                    | AudioCodecsHostDecodeExplanationReason::UnsupportedEncoding
            ),
            "cut at {cut}: {reason:?}"
        );
    }
    // Every Ogg page carries a CRC, so a flipped byte anywhere is reported rather than decoded.
    for position in (0..input.len()).step_by(37) {
        let mut corrupted = input.clone();
        corrupted[position] ^= 0x5a;
        let reason = explain_audio_codecs_host_decode(&host, &corrupted, "audio/ogg", None).reason;
        assert_ne!(
            reason,
            AudioCodecsHostDecodeExplanationReason::Ready,
            "flip at {position}"
        );
    }
}

#[test]
fn plays_a_decoded_opus_stream_from_a_seek_offset_to_its_end() {
    let frames = 9_600usize;
    let mono = tone(frames, 0);
    let decoded = decode_ogg_opus(&encode_ogg_opus(std::slice::from_ref(&mono), 128_000, 960));
    let samples = read_channel(&decoded, 0);
    assert_eq!(samples.len(), frames);

    let provider: ProviderRef = Arc::new(());
    let state = create_software_audio_mixer(&provider);
    let device = create_software_audio_mixer_capabilities(&state)
        .device
        .unwrap();
    let handle = (device.create_device)(48_000.0);
    let channels = decoded.read().unwrap().channels.to_vec();
    let buffer = (device.create_buffer)(handle, 1, frames, 48_000.0, &channels);
    let source = (device.create_source)(handle, buffer);

    // Seek to 0.1 s (frame 4800), then play 400 frames past the end of the stream.
    (device.start_source)(source, 0.1, 0.0);
    let mut out = vec![9.0_f32; 5_200 * 2];
    mix_software_audio_frames(&mut out, &state, handle);
    let left: Vec<f32> = out.chunks_exact(2).map(|frame| frame[0]).collect();
    // The mixer's pan law scales a centred mono source; fit that one gain by least squares.
    let expected = &samples[4_800..];
    let gain = left[..4_800]
        .iter()
        .zip(expected)
        .map(|(a, b)| a * b)
        .sum::<f32>()
        / expected.iter().map(|b| b * b).sum::<f32>();
    for (index, &sample) in left[..4_800].iter().enumerate() {
        assert!(
            (sample - samples[4_800 + index] * gain).abs() < 1e-5,
            "frame {index}: {sample} vs {}",
            samples[4_800 + index]
        );
    }
    // End of stream: everything after the last decoded frame is silence.
    assert!(out[4_800 * 2..].iter().all(|&sample| sample == 0.0));
}
