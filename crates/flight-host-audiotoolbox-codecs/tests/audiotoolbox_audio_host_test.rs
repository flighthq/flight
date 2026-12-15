use std::sync::{Arc, RwLock};

use flight_audio::AudioBuffer;
use flight_entity::{Ref, Uint8Array};
use flight_host_audiotoolbox_codecs::*;
use flight_stream::{abort_controller, create_abort_controller};

use crate::support::*;

const INPUT: &[u8] = b"an AAC stream of no particular content, read back through callbacks";

fn create_host(scenario: FakeScenario) -> AudioToolboxAudioHost {
    let api = create_fake_audiotoolbox_api(scenario);
    return create_audiotoolbox_audio_host(&api, None).unwrap();
}

// Every channel's samples, planar, in order.
fn read_channels(buffer: &Ref<AudioBuffer>) -> Vec<Vec<f32>> {
    let buffer = buffer.read().unwrap();
    return buffer
        .channels
        .iter()
        .map(|channel| channel.read().unwrap().to_vec())
        .collect();
}

fn verify_buffer(buffer: &Ref<AudioBuffer>, channels: usize, frames: usize, sample_rate: f32) {
    {
        let buffer = buffer.read().unwrap();
        assert_eq!((buffer.length, buffer.sample_rate), (frames, sample_rate));
    }
    let planar = read_channels(buffer);
    assert_eq!(planar.len(), channels);
    for (channel, samples) in planar.iter().enumerate() {
        assert_eq!(samples.len(), frames);
        for (frame, sample) in samples.iter().enumerate() {
            assert_eq!(
                *sample,
                get_fake_sample(frame, channel),
                "frame {frame} channel {channel}"
            );
        }
    }
}

mod create_audiotoolbox_audio_host {
    use super::*;

    #[test]
    fn fills_the_aac_and_mp4_slots_only() {
        let host = create_host(create_scenario());
        let decode = get_audiotoolbox_audio_host_decode_capabilities(&host);
        assert!(decode.aac.is_some() && decode.mp4.is_some());
        assert!(decode.flac.is_none() && decode.mp3.is_none() && decode.ogg.is_none());
        assert!(decode.wav.is_none() && decode.webm.is_none());
    }

    #[test]
    fn refuses_options_out_of_range() {
        let api = create_fake_audiotoolbox_api(create_scenario());
        let mut options = create_audiotoolbox_audio_host_options();
        options.max_channels = 33;
        assert!(create_audiotoolbox_audio_host(&api, Some(&options)).is_none());
    }
}

mod create_audiotoolbox_audio_host_options {
    use super::*;

    #[test]
    fn matches_the_other_aac_providers_defaults() {
        let options = create_audiotoolbox_audio_host_options();
        assert_eq!(options.max_channels, 32);
        assert_eq!(options.max_decoded_samples, 64 * 1024 * 1024);
        assert_eq!(options.max_encoded_bytes, 256 * 1024 * 1024);
    }
}

mod decode_audio_with_audiotoolbox_audio_host {
    use super::*;

    // ADTS input is read back byte for byte through the callbacks, opened with the ADTS hint,
    // converted to interleaved packed float at the file's own rate, and returned planar across
    // several partial reads. The wrapper and the file are both closed.
    #[test]
    fn decodes_adts_to_planar_float_across_partial_reads() {
        let host = create_host(create_scenario());
        let buffer =
            decode_audio_with_audiotoolbox_audio_host(&host, INPUT, "audio/aac", None).unwrap();
        verify_buffer(&buffer, 2, 2_500, 44_100.0);
        let log = get_fake_log();
        assert_eq!(log.read_back, INPUT);
        assert_eq!(log.hint, u32::from_be_bytes(*b"adts"));
        let client = log.client_format.unwrap();
        assert_eq!(client.format_id, u32::from_be_bytes(*b"lpcm"));
        assert_eq!(client.format_flags, 1 | 8);
        assert_eq!(
            (client.channels_per_frame, client.bits_per_channel),
            (2, 32)
        );
        assert_eq!((client.bytes_per_frame, client.bytes_per_packet), (8, 8));
        assert_eq!(client.sample_rate, 44_100.0);
        assert_eq!(log.reads, 4);
        assert_eq!((log.opened, log.disposed, log.closed), (1, 1, 1));
    }

    #[test]
    fn opens_mp4_with_the_m4a_hint_and_keeps_mono() {
        let mut scenario = create_scenario();
        scenario.channels = 1;
        scenario.sample_rate = 48_000.0;
        let host = create_host(scenario);
        let buffer = decode_audio_with_audiotoolbox_audio_host(
            &host,
            INPUT,
            "audio/mp4; codecs=mp4a.40.2",
            None,
        )
        .unwrap();
        verify_buffer(&buffer, 1, 2_500, 48_000.0);
        assert_eq!(get_fake_log().hint, u32::from_be_bytes(*b"m4af"));
    }

    #[test]
    fn decodes_through_the_retained_capability_slot() {
        let host = create_host(create_scenario());
        let slot = get_audiotoolbox_audio_host_decode_capabilities(&host)
            .aac
            .clone()
            .unwrap();
        let bytes: Ref<Box<Uint8Array>> = Arc::new(RwLock::new(Box::from(INPUT)));
        let buffer = block_on((slot.decode)(bytes, create_abort_controller().signal)).unwrap();
        verify_buffer(&buffer, 2, 2_500, 44_100.0);
    }
}

mod dispose_audiotoolbox_audio_host {
    use super::*;

    #[test]
    fn makes_retained_capabilities_fail_closed() {
        let mut host = create_host(create_scenario());
        let codec = get_audiotoolbox_audio_host_codec_capability(&host).clone();
        assert!((codec.can_play_type)("audio/aac"));
        dispose_audiotoolbox_audio_host(&mut host);
        assert!(!(codec.can_play_type)("audio/aac"));
        assert!(
            decode_audio_with_audiotoolbox_audio_host(&host, INPUT, "audio/aac", None).is_none()
        );
        assert_eq!(get_fake_log().opened, 0);
    }
}

mod explain_audiotoolbox_audio_host_decode {
    use super::*;

    fn explain(
        scenario: FakeScenario,
        bytes: &[u8],
        mime_type: &str,
    ) -> AudioToolboxAudioDecodeExplanationReason {
        let host = create_host(scenario);
        return explain_audiotoolbox_audio_host_decode(&host, bytes, mime_type, None).reason;
    }

    #[test]
    fn names_each_refusal() {
        use AudioToolboxAudioDecodeExplanationReason as Reason;
        assert_eq!(
            explain(create_scenario(), INPUT, "audio/aac"),
            Reason::Ready
        );
        assert_eq!(
            explain(create_scenario(), INPUT, "audio/ogg"),
            Reason::UnsupportedMimeType
        );
        assert_eq!(
            explain(create_scenario(), b"", "audio/aac"),
            Reason::EmptyInput
        );
        assert_eq!(
            explain(create_scenario(), b"BAD input", "audio/aac"),
            Reason::MalformedInput
        );
        let mut scenario = create_scenario();
        scenario.has_stream = false;
        assert_eq!(explain(scenario, INPUT, "audio/aac"), Reason::NoAudioStream);
        let mut scenario = create_scenario();
        scenario.channels = 0;
        assert_eq!(
            explain(scenario, INPUT, "audio/aac"),
            Reason::UnsupportedChannelCount
        );
        let mut scenario = create_scenario();
        scenario.sample_rate = 1_000.0;
        assert_eq!(
            explain(scenario, INPUT, "audio/aac"),
            Reason::UnsupportedSampleRate
        );
        let mut scenario = create_scenario();
        scenario.total_frames = 0;
        assert_eq!(explain(scenario, INPUT, "audio/aac"), Reason::NoAudioFrames);
    }

    #[test]
    fn stops_at_the_decoded_sample_limit_and_an_aborted_signal() {
        use AudioToolboxAudioDecodeExplanationReason as Reason;
        let api = create_fake_audiotoolbox_api(create_scenario());
        let mut options = create_audiotoolbox_audio_host_options();
        options.max_decoded_samples = 3_000;
        let host = create_audiotoolbox_audio_host(&api, Some(&options)).unwrap();
        assert_eq!(
            explain_audiotoolbox_audio_host_decode(&host, INPUT, "audio/aac", None).reason,
            Reason::ResourceLimitExceeded
        );
        assert_eq!(get_fake_log().disposed, 1, "the files close on every exit");
        let controller = create_abort_controller();
        abort_controller(&controller, None);
        assert_eq!(
            explain_audiotoolbox_audio_host_decode(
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

mod explain_audiotoolbox_audio_host_options {
    use super::*;

    #[test]
    fn names_each_out_of_range_limit() {
        use AudioToolboxAudioHostOptionsExplanationReason as Reason;
        let mut options = create_audiotoolbox_audio_host_options();
        assert_eq!(
            explain_audiotoolbox_audio_host_options(&options).reason,
            Reason::Valid
        );
        options.max_channels = 0;
        assert_eq!(
            explain_audiotoolbox_audio_host_options(&options).reason,
            Reason::MaxChannelsOutOfRange
        );
        let mut options = create_audiotoolbox_audio_host_options();
        options.max_decoded_samples = 0;
        assert_eq!(
            explain_audiotoolbox_audio_host_options(&options).reason,
            Reason::MaxDecodedSamplesZero
        );
    }
}

mod get_audiotoolbox_audio_host_codec_capability {
    use super::*;

    #[test]
    fn plays_aac_types_and_refuses_other_codecs() {
        let host = create_host(create_scenario());
        let codec = get_audiotoolbox_audio_host_codec_capability(&host);
        assert!((codec.can_play_type)("audio/mp4; codecs=\"mp4a.40.2\""));
        assert!(!(codec.can_play_type)("audio/mp4; codecs=\"opus\""));
        assert!(!(codec.can_play_type)("audio/ogg"));
    }
}

mod get_audiotoolbox_audio_host_decode_capabilities {
    use super::*;

    #[test]
    fn carries_the_host_provider() {
        let host = create_host(create_scenario());
        let provider = get_audiotoolbox_audio_host_provider(&host);
        let decode = get_audiotoolbox_audio_host_decode_capabilities(&host);
        assert!(Arc::ptr_eq(
            &decode.aac.as_ref().unwrap().provider,
            provider
        ));
    }
}

mod get_audiotoolbox_audio_host_provider {
    use super::*;

    #[test]
    fn is_distinct_per_host() {
        let first = create_host(create_scenario());
        let second = create_host(create_scenario());
        assert!(!Arc::ptr_eq(
            get_audiotoolbox_audio_host_provider(&first),
            get_audiotoolbox_audio_host_provider(&second)
        ));
    }
}

mod is_audiotoolbox_audio_host_disposed {
    use super::*;

    #[test]
    fn changes_after_dispose() {
        let mut host = create_host(create_scenario());
        assert!(!is_audiotoolbox_audio_host_disposed(&host));
        dispose_audiotoolbox_audio_host(&mut host);
        assert!(is_audiotoolbox_audio_host_disposed(&host));
    }
}

mod resolve_audiotoolbox_audio_format {
    use super::*;

    #[test]
    fn routes_the_aac_and_mp4_aliases() {
        assert_eq!(
            resolve_audiotoolbox_audio_format("audio/aacp"),
            Some(AudioToolboxAudioFormat::Aac)
        );
        assert_eq!(
            resolve_audiotoolbox_audio_format("audio/x-m4a"),
            Some(AudioToolboxAudioFormat::Mp4)
        );
        assert_eq!(resolve_audiotoolbox_audio_format("audio/mpeg"), None);
    }
}
