use std::sync::Arc;

use flight_audio::{AudioBuffer, get_audio_decode_slot};
use flight_entity::Ref;
use flight_host_gstreamer_codecs::*;
use flight_stream::{abort_controller, create_abort_controller};

use crate::support::*;

fn require_aac() -> bool {
    return std::env::var("FLIGHT_GSTREAMER_AAC_TEST").as_deref() == Ok("1");
}

fn read_reference_file(name: &str) -> Option<Vec<u8>> {
    // Parallel decode tests share the same optional on-disk download.
    static CACHE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = CACHE.lock().unwrap();
    let bytes = read_verified_stream_file(name);
    assert!(
        bytes.is_some() || !require_aac(),
        "missing AAC fixture {name}"
    );
    return bytes;
}

fn create_test_host() -> Option<GstreamerAudioHost> {
    let api = load_test_gstreamer();
    assert!(api.is_some() || !require_aac(), "GStreamer is required");
    let host = create_gstreamer_audio_host(&api?, None).expect("default AAC options");
    let slots = get_gstreamer_audio_host_decode_capabilities(&host);
    if slots.aac.is_none() || slots.mp4.is_none() {
        let why = explain_gstreamer_audio_host_decode(&host, &[1], "audio/mp4", None);
        assert!(!require_aac(), "{why:?}");
        eprintln!("skipping AAC decode: {why:?}");
        return None;
    }
    return Some(host);
}

// The two reference files hold the same mono 44.1 kHz AAC-LC effect: 14 ADTS frames of 1,024
// samples. Decoders differ in how much encoder priming they trim, so the length is a range, and
// the samples must not be silent.
fn verify_reference_effect(buffer: &Ref<AudioBuffer>) {
    let buffer = buffer.read().unwrap();
    assert_eq!(buffer.sample_rate, 44_100.0);
    assert_eq!(buffer.channels.len(), 1);
    assert!(
        (10 * 1024..=14 * 1024).contains(&buffer.length),
        "{}",
        buffer.length
    );
    let peak = buffer.channels[0]
        .read()
        .unwrap()
        .iter()
        .fold(0.0f32, |peak, sample| peak.max(sample.abs()));
    assert!(peak > 0.01, "peak {peak}");
}

mod create_gstreamer_audio_host {
    use super::*;

    #[test]
    fn rejects_out_of_range_options() {
        let Some(api) = load_test_gstreamer() else {
            return;
        };
        let mut options = create_gstreamer_audio_host_options();
        options.max_channels = 0;
        assert!(create_gstreamer_audio_host(&api, Some(&options)).is_none());
    }

    // The host fills only the AAC and MP4 slots, and each routes through flight-audio's slot table.
    #[test]
    fn fills_the_aac_and_mp4_slots() {
        let Some(host) = create_test_host() else {
            return;
        };
        let decode = get_gstreamer_audio_host_decode_capabilities(&host);
        assert!(decode.aac.is_some() && decode.mp4.is_some());
        assert!(decode.flac.is_none() && decode.mp3.is_none() && decode.ogg.is_none());
        assert!(decode.wav.is_none() && decode.webm.is_none());
        assert!(get_audio_decode_slot(decode, "audio/x-m4a").is_some());
        assert!(Arc::ptr_eq(
            &decode.aac.as_ref().unwrap().provider,
            get_gstreamer_audio_host_provider(&host)
        ));
    }
}

mod create_gstreamer_audio_host_options {
    use super::*;

    #[test]
    fn returns_the_default_limits() {
        let options = create_gstreamer_audio_host_options();
        assert_eq!(options.max_channels, 32);
        assert_eq!(options.max_decoded_samples, 64 * 1024 * 1024);
        assert_eq!(options.max_encoded_bytes, 256 * 1024 * 1024);
    }
}

mod decode_audio_with_gstreamer_audio_host {
    use super::*;

    #[test]
    fn decodes_adts_aac() {
        let Some(host) = create_test_host() else {
            return;
        };
        let Some(bytes) = read_reference_file("sfx.adts") else {
            return;
        };
        let decoded = decode_audio_with_gstreamer_audio_host(&host, &bytes, "audio/aac", None);
        verify_reference_effect(&decoded.expect("an AAC buffer"));
    }

    #[test]
    fn decodes_aac_in_an_m4a_file() {
        let Some(host) = create_test_host() else {
            return;
        };
        let Some(bytes) = read_reference_file("sfx.m4a") else {
            return;
        };
        let decoded = decode_audio_with_gstreamer_audio_host(&host, &bytes, "audio/mp4", None);
        verify_reference_effect(&decoded.expect("an AAC buffer"));
    }

    #[test]
    fn decodes_through_the_retained_slot_callback() {
        let Some(host) = create_test_host() else {
            return;
        };
        let Some(bytes) = read_reference_file("sfx.adts") else {
            return;
        };
        let slot = get_gstreamer_audio_host_decode_capabilities(&host)
            .aac
            .clone()
            .unwrap();
        let decoded = block_on((slot.decode)(
            create_byte_handle(&bytes),
            create_abort_controller().signal,
        ));
        verify_reference_effect(&decoded.expect("an AAC buffer"));
    }

    #[test]
    fn returns_none_for_garbage() {
        let Some(host) = create_test_host() else {
            return;
        };
        assert!(
            decode_audio_with_gstreamer_audio_host(&host, &[0x13; 512], "audio/aac", None)
                .is_none()
        );
        let controller = create_abort_controller();
        abort_controller(&controller, None);
        let signal = controller.signal.clone();
        assert!(
            decode_audio_with_gstreamer_audio_host(&host, &[1], "audio/aac", Some(&signal))
                .is_none()
        );
    }
}

mod dispose_gstreamer_audio_host {
    use super::*;

    #[test]
    fn fails_closed_after_dispose() {
        let Some(mut host) = create_test_host() else {
            return;
        };
        let codec = get_gstreamer_audio_host_codec_capability(&host).clone();
        assert!((codec.can_play_type)("audio/mp4; codecs=mp4a.40.2"));
        dispose_gstreamer_audio_host(&mut host);
        dispose_gstreamer_audio_host(&mut host);
        assert!(is_gstreamer_audio_host_disposed(&host));
        assert!(!(codec.can_play_type)("audio/mp4; codecs=mp4a.40.2"));
        assert_eq!(
            explain_gstreamer_audio_host_decode(&host, &[1], "audio/aac", None).reason,
            GstreamerAudioDecodeExplanationReason::Disposed
        );
    }
}

mod explain_gstreamer_audio_host_decode {
    use super::*;

    #[test]
    fn explains_missing_plugins_without_advertising_the_slot() {
        let Some(mut api) = load_test_gstreamer() else {
            return;
        };
        unsafe extern "C" fn missing(
            _: *const std::ffi::c_char,
            _: *const std::ffi::c_char,
        ) -> *mut std::ffi::c_void {
            return std::ptr::null_mut();
        }
        api.element_factory_make = missing;
        let host = create_gstreamer_audio_host(&api, None).unwrap();
        let slots = get_gstreamer_audio_host_decode_capabilities(&host);
        assert!(slots.aac.is_none() && slots.mp4.is_none());
        assert!(!(get_gstreamer_audio_host_codec_capability(&host).can_play_type)("audio/aac"));
        let why = explain_gstreamer_audio_host_decode(&host, &[1], "audio/aac", None);
        assert_eq!(
            why.reason,
            GstreamerAudioDecodeExplanationReason::DecoderMissing
        );
        assert!(why.message.contains("appsrc"));
    }

    #[test]
    fn enforces_the_decoded_sample_limit() {
        let Some(api) = load_test_gstreamer() else {
            return;
        };
        let mut options = create_gstreamer_audio_host_options();
        options.max_decoded_samples = 1;
        let host = create_gstreamer_audio_host(&api, Some(&options)).unwrap();
        if get_gstreamer_audio_host_decode_capabilities(&host)
            .aac
            .is_none()
        {
            return;
        }
        if let Some(bytes) = read_reference_file("sfx.adts") {
            let why = explain_gstreamer_audio_host_decode(&host, &bytes, "audio/aac", None);
            assert_eq!(
                why.reason,
                GstreamerAudioDecodeExplanationReason::ResourceLimitExceeded
            );
        }
    }

    #[test]
    fn names_each_refusal() {
        let Some(host) = create_test_host() else {
            return;
        };
        let reason = |bytes: &[u8], mime: &str| {
            return explain_gstreamer_audio_host_decode(&host, bytes, mime, None).reason;
        };
        assert_eq!(
            reason(&[1], "audio/ogg"),
            GstreamerAudioDecodeExplanationReason::UnsupportedMimeType
        );
        assert_eq!(
            reason(&[], "audio/aac"),
            GstreamerAudioDecodeExplanationReason::EmptyInput
        );
        if let Some(bytes) = read_reference_file("sfx.adts") {
            assert_eq!(
                reason(&bytes, "audio/aac"),
                GstreamerAudioDecodeExplanationReason::Ready
            );
        }
    }
}

mod explain_gstreamer_audio_host_options {
    use super::*;

    #[test]
    fn names_the_rejected_field() {
        let mut options = create_gstreamer_audio_host_options();
        assert_eq!(
            explain_gstreamer_audio_host_options(&options).reason,
            GstreamerAudioHostOptionsExplanationReason::Valid
        );
        options.max_channels = 33;
        assert_eq!(
            explain_gstreamer_audio_host_options(&options).reason,
            GstreamerAudioHostOptionsExplanationReason::MaxChannelsOutOfRange
        );
        options = create_gstreamer_audio_host_options();
        options.max_decoded_samples = 0;
        assert_eq!(
            explain_gstreamer_audio_host_options(&options).reason,
            GstreamerAudioHostOptionsExplanationReason::MaxDecodedSamplesZero
        );
        options = create_gstreamer_audio_host_options();
        options.max_encoded_bytes = 0;
        assert_eq!(
            explain_gstreamer_audio_host_options(&options).reason,
            GstreamerAudioHostOptionsExplanationReason::MaxEncodedBytesZero
        );
    }
}

mod get_gstreamer_audio_host_codec_capability {
    use super::*;

    #[test]
    fn plays_only_aac_types() {
        let Some(host) = create_test_host() else {
            return;
        };
        let codec = get_gstreamer_audio_host_codec_capability(&host);
        assert!((codec.can_play_type)("audio/aac"));
        assert!((codec.can_play_type)("audio/mp4; codecs=\"mp4a.40.5\""));
        assert!(!(codec.can_play_type)("audio/mp4; codecs=opus"));
        assert!(!(codec.can_play_type)("audio/mpeg"));
    }
}

mod get_gstreamer_audio_host_decode_capabilities {
    use super::*;

    #[test]
    fn borrows_the_same_record_each_call() {
        let Some(host) = create_test_host() else {
            return;
        };
        let first = get_gstreamer_audio_host_decode_capabilities(&host) as *const _;
        let second = get_gstreamer_audio_host_decode_capabilities(&host) as *const _;
        assert_eq!(first, second);
    }
}

mod get_gstreamer_audio_host_provider {
    use super::*;

    #[test]
    fn is_shared_by_the_codec_capability() {
        let Some(host) = create_test_host() else {
            return;
        };
        assert!(Arc::ptr_eq(
            get_gstreamer_audio_host_provider(&host),
            &get_gstreamer_audio_host_codec_capability(&host).provider
        ));
    }
}

mod is_gstreamer_audio_host_disposed {
    use super::*;

    #[test]
    fn starts_live() {
        let Some(host) = create_test_host() else {
            return;
        };
        assert!(!is_gstreamer_audio_host_disposed(&host));
    }
}

mod resolve_gstreamer_audio_format {
    use super::*;

    #[test]
    fn routes_by_the_slot_essence_aliases() {
        assert_eq!(
            resolve_gstreamer_audio_format("audio/aacp"),
            Some(GstreamerAudioFormat::Aac)
        );
        assert_eq!(
            resolve_gstreamer_audio_format("AUDIO/X-M4A; codecs=mp4a.40.2"),
            Some(GstreamerAudioFormat::Mp4)
        );
        assert_eq!(resolve_gstreamer_audio_format("audio/ogg"), None);
    }
}
