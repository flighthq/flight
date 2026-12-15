use std::sync::{Arc, RwLock};

use flight_audio::AudioBuffer;
use flight_entity::{Ref, Uint8Array};
use flight_host_mediacodec_codecs::*;
use flight_stream::{abort_controller, create_abort_controller};

use crate::audio_support::*;

const INPUT: &[u8] = b"an MP4 file of no particular content, read back through the data source";

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let mut future = Box::pin(future);
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn create_host(scenario: FakeAudioScenario) -> MediaCodecAudioHost {
    let api = create_fake_mediacodec_audio_api(scenario);
    return create_mediacodec_audio_host(&api, None).unwrap();
}

fn verify_buffer(buffer: &Ref<AudioBuffer>, channels: usize, frames: usize, sample_rate: f32) {
    let buffer = buffer.read().unwrap();
    assert_eq!((buffer.length, buffer.sample_rate), (frames, sample_rate));
    assert_eq!(buffer.channels.len(), channels);
    for (channel, samples) in buffer.channels.iter().enumerate() {
        let samples = samples.read().unwrap();
        assert_eq!(samples.len(), frames);
        for (frame, sample) in samples.iter().enumerate() {
            assert_eq!(
                *sample,
                get_fake_audio_sample(frame, channel),
                "frame {frame} channel {channel}"
            );
        }
    }
}

mod create_mediacodec_audio_host {
    use super::*;

    #[test]
    fn fills_the_aac_and_mp4_slots_when_the_device_has_a_decoder() {
        let host = create_host(create_audio_scenario());
        let decode = get_mediacodec_audio_host_decode_capabilities(&host);
        assert!(decode.aac.is_some() && decode.mp4.is_some());
        assert!(decode.flac.is_none() && decode.mp3.is_none() && decode.ogg.is_none());
        assert!(decode.wav.is_none() && decode.webm.is_none());
        assert_eq!(
            get_fake_audio_log().codec_deleted,
            1,
            "the availability probe is released"
        );
    }

    #[test]
    fn leaves_every_slot_empty_without_a_decoder() {
        let mut scenario = create_audio_scenario();
        scenario.has_decoder = false;
        let host = create_host(scenario);
        let decode = get_mediacodec_audio_host_decode_capabilities(&host);
        assert!(decode.aac.is_none() && decode.mp4.is_none());
        assert!(!(get_mediacodec_audio_host_codec_capability(&host).can_play_type)("audio/aac"));
    }
}

mod create_mediacodec_audio_host_options {
    use super::*;

    #[test]
    fn matches_the_other_aac_providers_defaults() {
        let options = create_mediacodec_audio_host_options();
        assert_eq!(options.max_channels, 32);
        assert_eq!(options.max_decoded_samples, 64 * 1024 * 1024);
        assert_eq!(options.max_encoded_bytes, 256 * 1024 * 1024);
    }
}

mod decode_audio_with_mediacodec_audio_host {
    use super::*;

    // The input is read back byte for byte through the data source; the first audio track (after a
    // video track) is selected and its decoder asked for float PCM; each sample is queued with its
    // time, then the end of the stream; the output follows the codec's announced layout (here a
    // doubled HE-AAC rate) rather than the track's; and every NDK object is released.
    #[test]
    fn decodes_the_first_audio_track_to_planar_float() {
        let host = create_host(create_audio_scenario());
        let buffer =
            decode_audio_with_mediacodec_audio_host(&host, INPUT, "audio/mp4", None).unwrap();
        verify_buffer(&buffer, 2, 3 * 1024, 44_100.0);
        let log = get_fake_audio_log();
        assert_eq!(log.read_back, INPUT);
        assert_eq!(log.selected, Some(1));
        assert_eq!(log.configured_encoding, Some(4));
        assert_eq!(log.inputs.len(), 4);
        for (index, input) in log.inputs[..3].iter().enumerate() {
            assert_eq!(
                *input,
                (vec![0xAA, index as u8, 0x55], index as u64 * 23_220, 0)
            );
        }
        assert_eq!(log.inputs[3], (vec![], 0, 4));
        assert_eq!(log.released, 4);
        assert_eq!((log.stopped, log.codec_deleted), (1, 2));
        assert_eq!((log.extractors_deleted, log.data_sources_deleted), (1, 1));
        assert_eq!(log.live_formats, 0);
    }

    // A decoder that keeps 16-bit output, with every input buffer busy for a while.
    #[test]
    fn converts_16_bit_output_and_waits_out_busy_inputs() {
        let mut scenario = create_audio_scenario();
        scenario.output_encoding = None;
        scenario.output_channels = 1;
        scenario.output_rate = 22_050;
        scenario.tracks = vec![("audio/mp4a-latm", 1, 22_050)];
        scenario.busy_inputs = 2;
        let host = create_host(scenario);
        let buffer =
            decode_audio_with_mediacodec_audio_host(&host, INPUT, "audio/aac", None).unwrap();
        verify_buffer(&buffer, 1, 3 * 1024, 22_050.0);
    }

    #[test]
    fn decodes_through_the_retained_capability_slot() {
        let host = create_host(create_audio_scenario());
        let slot = get_mediacodec_audio_host_decode_capabilities(&host)
            .mp4
            .clone()
            .unwrap();
        let bytes: Ref<Box<Uint8Array>> = Arc::new(RwLock::new(Box::from(INPUT)));
        let buffer = block_on((slot.decode)(bytes, create_abort_controller().signal)).unwrap();
        verify_buffer(&buffer, 2, 3 * 1024, 44_100.0);
    }
}

mod dispose_mediacodec_audio_host {
    use super::*;

    #[test]
    fn makes_retained_capabilities_fail_closed() {
        let mut host = create_host(create_audio_scenario());
        let codec = get_mediacodec_audio_host_codec_capability(&host).clone();
        assert!((codec.can_play_type)("audio/aac"));
        dispose_mediacodec_audio_host(&mut host);
        assert!(!(codec.can_play_type)("audio/aac"));
        assert!(decode_audio_with_mediacodec_audio_host(&host, INPUT, "audio/aac", None).is_none());
        assert!(get_fake_audio_log().read_back.is_empty());
    }
}

mod explain_mediacodec_audio_host_decode {
    use super::*;

    fn explain(
        scenario: FakeAudioScenario,
        bytes: &[u8],
        mime_type: &str,
    ) -> MediaCodecAudioDecodeExplanationReason {
        let host = create_host(scenario);
        return explain_mediacodec_audio_host_decode(&host, bytes, mime_type, None).reason;
    }

    #[test]
    fn names_each_refusal() {
        use MediaCodecAudioDecodeExplanationReason as Reason;
        assert_eq!(
            explain(create_audio_scenario(), INPUT, "audio/aac"),
            Reason::Ready
        );
        assert_eq!(
            explain(create_audio_scenario(), INPUT, "audio/ogg"),
            Reason::UnsupportedMimeType
        );
        assert_eq!(
            explain(create_audio_scenario(), b"", "audio/aac"),
            Reason::EmptyInput
        );
        assert_eq!(
            explain(create_audio_scenario(), b"BAD input", "audio/aac"),
            Reason::MalformedInput
        );
        let mut scenario = create_audio_scenario();
        scenario.tracks = vec![("video/avc", 0, 0)];
        assert_eq!(explain(scenario, INPUT, "audio/mp4"), Reason::NoAudioStream);
        let mut scenario = create_audio_scenario();
        scenario.tracks = vec![("audio/opus", 2, 48_000)];
        assert_eq!(explain(scenario, INPUT, "audio/mp4"), Reason::NoAudioStream);
        let mut scenario = create_audio_scenario();
        scenario.tracks = vec![("audio/mp4a-latm", 0, 44_100)];
        assert_eq!(
            explain(scenario, INPUT, "audio/aac"),
            Reason::UnsupportedChannelCount
        );
        let mut scenario = create_audio_scenario();
        scenario.output_rate = 1_000;
        assert_eq!(
            explain(scenario, INPUT, "audio/aac"),
            Reason::UnsupportedSampleRate
        );
        let mut scenario = create_audio_scenario();
        scenario.samples = 0;
        assert_eq!(explain(scenario, INPUT, "audio/aac"), Reason::NoAudioFrames);
        let mut scenario = create_audio_scenario();
        scenario.output_encoding = Some(3);
        assert_eq!(explain(scenario, INPUT, "audio/aac"), Reason::DecodeFailed);
    }

    #[test]
    fn stops_at_the_decoded_sample_limit_and_an_aborted_signal() {
        use MediaCodecAudioDecodeExplanationReason as Reason;
        let api = create_fake_mediacodec_audio_api(create_audio_scenario());
        let mut options = create_mediacodec_audio_host_options();
        options.max_decoded_samples = 3_000;
        let host = create_mediacodec_audio_host(&api, Some(&options)).unwrap();
        assert_eq!(
            explain_mediacodec_audio_host_decode(&host, INPUT, "audio/aac", None).reason,
            Reason::ResourceLimitExceeded
        );
        let log = get_fake_audio_log();
        assert_eq!(
            (log.extractors_deleted, log.live_formats),
            (1, 0),
            "every exit releases"
        );
        let controller = create_abort_controller();
        abort_controller(&controller, None);
        assert_eq!(
            explain_mediacodec_audio_host_decode(
                &host,
                INPUT,
                "audio/aac",
                Some(&controller.signal)
            )
            .reason,
            Reason::Aborted
        );
    }
}

mod explain_mediacodec_audio_host_options {
    use super::*;

    #[test]
    fn names_each_out_of_range_limit() {
        use MediaCodecAudioHostOptionsExplanationReason as Reason;
        let mut options = create_mediacodec_audio_host_options();
        assert_eq!(
            explain_mediacodec_audio_host_options(&options).reason,
            Reason::Valid
        );
        options.max_encoded_bytes = 0;
        assert_eq!(
            explain_mediacodec_audio_host_options(&options).reason,
            Reason::MaxEncodedBytesZero
        );
    }
}

mod get_mediacodec_audio_host_codec_capability {
    use super::*;

    #[test]
    fn plays_aac_types_and_refuses_other_codecs() {
        let host = create_host(create_audio_scenario());
        let codec = get_mediacodec_audio_host_codec_capability(&host);
        assert!((codec.can_play_type)("audio/mp4; codecs=\"mp4a.40.5\""));
        assert!(!(codec.can_play_type)("audio/mp4; codecs=\"opus\""));
        assert!(!(codec.can_play_type)("audio/flac"));
    }
}

mod get_mediacodec_audio_host_decode_capabilities {
    use super::*;

    #[test]
    fn carries_the_host_provider() {
        let host = create_host(create_audio_scenario());
        let provider = get_mediacodec_audio_host_provider(&host);
        let decode = get_mediacodec_audio_host_decode_capabilities(&host);
        assert!(Arc::ptr_eq(
            &decode.mp4.as_ref().unwrap().provider,
            provider
        ));
    }
}

mod get_mediacodec_audio_host_provider {
    use super::*;

    #[test]
    fn is_distinct_per_host() {
        let first = create_host(create_audio_scenario());
        let second = create_host(create_audio_scenario());
        assert!(!Arc::ptr_eq(
            get_mediacodec_audio_host_provider(&first),
            get_mediacodec_audio_host_provider(&second)
        ));
    }
}

mod is_mediacodec_audio_host_disposed {
    use super::*;

    #[test]
    fn changes_after_dispose() {
        let mut host = create_host(create_audio_scenario());
        assert!(!is_mediacodec_audio_host_disposed(&host));
        dispose_mediacodec_audio_host(&mut host);
        assert!(is_mediacodec_audio_host_disposed(&host));
    }
}

mod resolve_mediacodec_audio_format {
    use super::*;

    #[test]
    fn routes_the_aac_and_mp4_aliases() {
        assert_eq!(
            resolve_mediacodec_audio_format("audio/aac"),
            Some(MediaCodecAudioFormat::Aac)
        );
        assert_eq!(
            resolve_mediacodec_audio_format("audio/m4a"),
            Some(MediaCodecAudioFormat::Mp4)
        );
        assert_eq!(resolve_mediacodec_audio_format("audio/wav"), None);
    }
}
