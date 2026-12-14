#![cfg(feature = "flac")]

use std::io::Cursor;
use std::sync::Arc;

use flac_codec::decode::FlacSampleReader;
use flac_codec::encode::{FlacSampleWriter, Options};
use flight_audio::get_audio_decode_slot;
use flight_host::ProviderRef;
use flight_host_audio_codecs::*;
use flight_media_mixer::{
    create_software_audio_mixer, create_software_audio_mixer_capabilities,
    mix_software_audio_frames,
};
use flight_stream::create_abort_controller;

use crate::support::*;

// Encodes planar integer PCM. FLAC is lossless, so every decode below is compared exactly.
fn encode_flac(sample_rate: u32, bits: u32, block_size: u16, channels: &[Vec<i32>]) -> Vec<u8> {
    let frames = channels[0].len();
    let options = Options::default().block_size(block_size).unwrap();
    let mut out = Cursor::new(Vec::new());
    {
        let mut writer = FlacSampleWriter::new(
            &mut out,
            options,
            sample_rate,
            bits,
            channels.len() as u8,
            Some((frames * channels.len()) as u64),
        )
        .unwrap();
        let mut interleaved = Vec::with_capacity(frames * channels.len());
        for frame in 0..frames {
            for channel in channels {
                interleaved.push(channel[frame]);
            }
        }
        writer.write(&interleaved).unwrap();
        writer.finalize().unwrap();
    }
    return out.into_inner();
}

// A deterministic signal that spans the full range of `bits`, so every bit of each sample is
// exercised: a sawtooth plus a per-channel offset, wrapped into the signed range.
fn signal(bits: u32, frames: usize, channel: usize) -> Vec<i32> {
    let span = 1i64 << bits;
    let min = -(1i64 << (bits - 1));
    return (0..frames)
        .map(|frame| {
            let value = (frame as i64 * 7919 + channel as i64 * 104_729) % span;
            return (min + value) as i32;
        })
        .collect();
}

fn normalized(samples: &[i32], bits: u32) -> Vec<f32> {
    let scale = 1.0 / (1u64 << (bits - 1)) as f32;
    return samples
        .iter()
        .map(|&sample| sample as f32 * scale)
        .collect();
}

fn decode(input: &[u8]) -> flight_entity::Ref<flight_audio::AudioBuffer> {
    let host = create_default_host();
    let capabilities = get_audio_codecs_host_decode_capabilities(&host);
    let slot = get_audio_decode_slot(capabilities, "audio/flac").unwrap();
    return block_on((slot.decode)(
        create_byte_handle(input),
        create_abort_controller().signal,
    ))
    .unwrap();
}

fn stereo_flac() -> Vec<u8> {
    let left = [-32_768, 0, 16_384, -1].repeat(64);
    let right = [32_767, -16_384, 0, 1].repeat(64);
    return encode_flac(48_000, 16, 4096, &[left, right]);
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
fn decodes_mono_and_stereo_exactly_across_widths_rates_and_block_sizes() {
    // Lossless: the stated tolerance is zero, since every width here scales by a power of two.
    for (sample_rate, bits, block_size) in [
        (8_000, 8, 192),
        (22_050, 12, 576),
        (44_100, 16, 1152),
        (48_000, 20, 2048),
        (96_000, 24, 4096),
        (192_000, 32, 4608),
    ] {
        for channel_count in [1usize, 2] {
            let frames = 3 * usize::from(block_size) + 17;
            let channels: Vec<Vec<i32>> = (0..channel_count)
                .map(|channel| signal(bits, frames, channel))
                .collect();
            let decoded = decode(&encode_flac(sample_rate, bits, block_size, &channels));
            assert_eq!(
                read_layout(&decoded),
                (channel_count, sample_rate as f32, frames),
                "{sample_rate} Hz, {bits} bits, block {block_size}"
            );
            for (index, channel) in channels.iter().enumerate() {
                assert_eq!(
                    read_channel(&decoded, index),
                    normalized(channel, bits),
                    "{sample_rate} Hz, {bits} bits, block {block_size}, channel {index}"
                );
            }
        }
    }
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

#[test]
fn fails_cleanly_on_every_truncation_and_on_corrupted_frames() {
    let host = create_default_host();
    let channels = vec![signal(16, 2000, 0), signal(16, 2000, 1)];
    let input = encode_flac(44_100, 16, 576, &channels);
    for cut in (0..input.len()).step_by(7) {
        let reason =
            explain_audio_codecs_host_decode(&host, &input[..cut], "audio/flac", None).reason;
        assert!(
            matches!(
                reason,
                AudioCodecsHostDecodeExplanationReason::EmptyInput
                    | AudioCodecsHostDecodeExplanationReason::TruncatedInput
                    | AudioCodecsHostDecodeExplanationReason::MalformedInput
            ),
            "cut at {cut}: {reason:?}"
        );
    }
    // Every byte past the metadata belongs to a CRC-checked frame, so any flip is reported.
    let audio_start = input.len() - 4000;
    for position in (audio_start..input.len()).step_by(97) {
        let mut corrupted = input.clone();
        corrupted[position] ^= 0x5a;
        let reason = explain_audio_codecs_host_decode(&host, &corrupted, "audio/flac", None).reason;
        assert_ne!(
            reason,
            AudioCodecsHostDecodeExplanationReason::Ready,
            "flip at {position}"
        );
    }
}

#[test]
fn seeks_the_pinned_decoder_to_the_same_samples_the_host_decodes() {
    let channels = vec![signal(16, 9000, 0), signal(16, 9000, 1)];
    let input = encode_flac(44_100, 16, 1152, &channels);
    let decoded = decode(&input);
    let left = read_channel(&decoded, 0);
    let right = read_channel(&decoded, 1);
    for target in [0u64, 1, 1151, 1152, 4000, 8999] {
        let mut reader = FlacSampleReader::new_seekable(Cursor::new(&input)).unwrap();
        reader.seek(target).unwrap();
        let mut pair = [0i32; 2];
        assert_eq!(reader.read(&mut pair).unwrap(), 2, "seek to {target}");
        let frame = target as usize;
        assert_eq!(
            normalized(&pair, 16),
            [left[frame], right[frame]],
            "seek to {target}"
        );
    }
}

#[test]
fn plays_a_decoded_flac_from_a_seek_offset_to_its_end() {
    let rate = 8_000u32;
    let frames = 2_000usize;
    let mono = signal(16, frames, 0);
    let decoded = decode(&encode_flac(rate, 16, 576, std::slice::from_ref(&mono)));
    let expected = normalized(&mono, 16);

    let provider: ProviderRef = Arc::new(());
    let state = create_software_audio_mixer(&provider);
    let device = create_software_audio_mixer_capabilities(&state)
        .device
        .unwrap();
    let handle = (device.create_device)(rate as f32);
    let channels = decoded.read().unwrap().channels.to_vec();
    let buffer = (device.create_buffer)(handle, 1, frames, rate as f32, &channels);
    let source = (device.create_source)(handle, buffer);

    // Seek to 0.125 s, which is frame 1000 at 8 kHz, then play past the end of the stream.
    (device.start_source)(source, 0.125, 0.0);
    let mut out = vec![9.0_f32; 1_200 * 2];
    mix_software_audio_frames(&mut out, &state, handle);
    for (index, frame) in out.chunks_exact(2).enumerate() {
        let expected_sample = expected.get(1_000 + index).copied().unwrap_or(0.0);
        for &sample in frame {
            // A centred mono source reaches both outputs at equal-power gain.
            assert!(
                (sample - expected_sample * std::f32::consts::FRAC_1_SQRT_2).abs() < 1e-5
                    || (sample - expected_sample).abs() < 1e-5,
                "frame {index}: {sample} vs {expected_sample}"
            );
        }
    }
    // End of stream: the 200 frames after the last decoded sample are silence.
    assert!(out[2_000..].iter().all(|&sample| sample == 0.0));
}
