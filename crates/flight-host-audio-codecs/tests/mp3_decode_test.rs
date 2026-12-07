#![cfg(feature = "mp3")]

use flight_host_audio_codecs::*;
use flight_stream::{abort_controller, create_abort_controller};

use crate::support::*;

const MP3: &str = "audio/mpeg";

fn explain(host: &AudioCodecsHost, bytes: &[u8]) -> AudioCodecsHostDecodeExplanation {
    return explain_audio_codecs_host_decode(host, bytes, MP3, None);
}

fn get_peak(samples: &[f32]) -> f32 {
    return samples
        .iter()
        .fold(0.0, |peak, value| return peak.max(value.abs()));
}

mod layout {
    use super::*;

    #[test]
    fn decodes_mono_rate_frames_and_bounded_samples() {
        let host = create_default_host();
        let bytes = encode_mp3_frame(&[true]).repeat(8);
        let buffer = decode_audio_with_audio_codecs_host(&host, &bytes, MP3, None).unwrap();
        assert_eq!(read_layout(&buffer), (1, 44_100.0, 8 * 1_152));
        let samples = read_channel(&buffer, 0);
        assert!(samples.iter().all(|value| return value.is_finite()));
        assert!(get_peak(&samples) > 0.01);
        assert_reason(
            &explain(&host, &bytes),
            AudioCodecsHostDecodeExplanationReason::Ready,
        );
    }

    #[test]
    fn keeps_stereo_channels_in_stream_order() {
        let host = create_default_host();
        for (loud, silent) in [(0, 1), (1, 0)] {
            let bytes = encode_mp3_frame(&[loud == 0, loud == 1]).repeat(8);
            let buffer = decode_audio_with_audio_codecs_host(&host, &bytes, MP3, None).unwrap();
            assert_eq!(read_layout(&buffer), (2, 44_100.0, 8 * 1_152));
            assert!(get_peak(&read_channel(&buffer, loud)) > 0.01);
            assert_eq!(get_peak(&read_channel(&buffer, silent)), 0.0);
        }
    }

    #[test]
    fn skips_a_leading_id3_tag() {
        let host = create_default_host();
        let frames = encode_mp3_frame(&[true]).repeat(8);
        // "ID3", version 2.3, no flags, then a 20-byte body of padding.
        let mut tagged = b"ID3\x03\0\0\0\0\0\x14".to_vec();
        tagged.extend_from_slice(&[0; 20]);
        tagged.extend_from_slice(&frames);
        let plain = decode_audio_with_audio_codecs_host(&host, &frames, MP3, None).unwrap();
        let buffer = decode_audio_with_audio_codecs_host(&host, &tagged, MP3, None).unwrap();
        assert_eq!(read_layout(&buffer), read_layout(&plain));
        assert_eq!(read_channel(&buffer, 0), read_channel(&plain, 0));
    }
}

mod failure {
    use super::*;

    #[test]
    fn input_without_frames_is_malformed() {
        let host = create_default_host();
        for bytes in [&b"not an mp3"[..], &[0; 4_096], b"ID3\x03\0\0\0\0\0\x14"] {
            assert_reason(
                &explain(&host, bytes),
                AudioCodecsHostDecodeExplanationReason::MalformedInput,
            );
        }
    }

    #[test]
    fn a_channel_count_change_is_unsupported() {
        let host = create_default_host();
        let mut bytes = encode_mp3_frame(&[true]).repeat(12);
        bytes.extend(encode_mp3_frame(&[true, true]).repeat(12));
        assert_reason(
            &explain(&host, &bytes),
            AudioCodecsHostDecodeExplanationReason::UnsupportedEncoding,
        );
    }

    #[test]
    fn limits_apply_to_channels_and_decoded_samples() {
        let bytes = encode_mp3_frame(&[true, true]).repeat(8);
        let samples = 8 * 1_152 * 2;
        let decode_within = |max_channels, max_decoded_samples| {
            let host = create_audio_codecs_host(Some(&AudioCodecsHostOptions {
                max_channels,
                max_decoded_samples,
                ..create_audio_codecs_host_options()
            }))
            .unwrap();
            return explain(&host, &bytes).reason;
        };
        assert_eq!(
            decode_within(2, samples),
            AudioCodecsHostDecodeExplanationReason::Ready
        );
        assert_eq!(
            decode_within(2, samples - 1),
            AudioCodecsHostDecodeExplanationReason::ResourceLimitExceeded
        );
        assert_eq!(
            decode_within(1, samples),
            AudioCodecsHostDecodeExplanationReason::ResourceLimitExceeded
        );
    }

    #[test]
    fn an_abort_stops_a_running_decode() {
        let host = create_default_host();
        let slot = get_audio_codecs_host_decode_capabilities(&host)
            .mp3
            .clone()
            .unwrap();
        let controller = create_abort_controller();
        let signal = controller.signal.clone();
        let bytes = create_byte_handle(&encode_mp3_frame(&[true, true]).repeat(20_000));
        let decoded = interrupt_running_decode(
            bytes,
            move |bytes| return block_on((slot.decode)(bytes, signal)),
            || abort_controller(&controller, None),
        );
        assert!(decoded.is_none());
    }
}
