//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_audio::AudioChannelState;
use flight_host::{AudioDeviceHandle, AudioSourceHandle};
use flight_signals::connect_signal;

use super::*;

fn stream() -> (Arc<Mutex<AudioMockState>>, flight_entity::Ref<AudioStream>) {
    let (state, device) = audio_host();
    let host_stream = audio_stream_host(&state);
    let stream = create_audio_stream(2, 44_100.0);
    assert!(play_audio_stream(
        &device,
        &host_stream,
        AudioDeviceHandle(1),
        &stream
    ));
    state.lock().unwrap().events.clear();
    return (state, stream);
}

fn take_events(state: &Arc<Mutex<AudioMockState>>) -> Vec<String> {
    return std::mem::take(&mut state.lock().unwrap().events);
}

mod create_audio_stream {
    use super::*;

    #[test]
    fn allocates_a_stopped_stream_at_unit_gain_and_centre_pan_without_a_source() {
        let stream = create_audio_stream(2, 48_000.0);
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(0)
        );
        assert_eq!(get_audio_stream_pending_length(&stream), 0);
        let stream = stream.read().unwrap();
        assert_eq!((stream.channels, stream.sample_rate), (2, 48_000.0));
        assert_eq!((stream.gain, stream.pan, stream.muted), (1.0, 0.0, false));
        assert_eq!(stream.state, AudioChannelState::Stopped);
    }
}

mod destroy_audio_stream {
    use super::*;

    #[test]
    fn releases_the_source_once_and_leaves_reads_at_zero() {
        let (state, stream) = stream();
        state.lock().unwrap().stream_pending = 9;
        destroy_audio_stream(&stream);
        destroy_audio_stream(&stream);
        assert_eq!(take_events(&state), ["destroy-source:20"]);
        assert_eq!(stream.read().unwrap().state, AudioChannelState::Stopped);
        assert_eq!(get_audio_stream_pending_length(&stream), 0);
        assert_eq!(get_audio_stream_position(&stream), 0);
        assert!(!queue_audio_stream_samples(&stream, &[0.0, 0.0]));
        assert!(take_events(&state).is_empty());
    }
}

mod get_audio_stream_effects {
    use super::*;

    #[test]
    fn reads_back_the_chain_last_set() {
        let stream = create_audio_stream(1, 48_000.0);
        let filter: AudioEffectRef = create_audio_filter_effect();
        set_audio_stream_effects(&stream, std::slice::from_ref(&filter));
        let effects = get_audio_stream_effects(&stream);
        assert_eq!(effects.len(), 1);
        assert!(Arc::ptr_eq(&effects[0], &filter));
    }
}

mod get_audio_stream_pending_length {
    use super::*;

    #[test]
    fn reads_the_frames_the_host_still_holds() {
        let (state, stream) = stream();
        state.lock().unwrap().stream_pending = 128;
        assert_eq!(get_audio_stream_pending_length(&stream), 128);
        assert_eq!(take_events(&state), ["pending:20"]);
    }
}

mod get_audio_stream_position {
    use super::*;

    #[test]
    fn reads_the_frames_the_host_has_played() {
        let (state, stream) = stream();
        state.lock().unwrap().stream_position = 64;
        assert_eq!(get_audio_stream_position(&stream), 64);
        assert_eq!(take_events(&state), ["position:20"]);
    }
}

mod get_audio_stream_source_handle {
    use super::*;

    #[test]
    fn returns_the_live_source_and_zero_after_destroy() {
        let (_, stream) = stream();
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(20)
        );
        destroy_audio_stream(&stream);
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(0)
        );
    }
}

mod is_audio_stream_playing {
    use super::*;

    #[test]
    fn follows_pause_and_resume() {
        let (_, stream) = stream();
        assert!(is_audio_stream_playing(&stream));
        pause_audio_stream(&stream);
        assert!(!is_audio_stream_playing(&stream));
        resume_audio_stream(&stream);
        assert!(is_audio_stream_playing(&stream));
    }
}

mod pause_audio_stream {
    use super::*;

    #[test]
    fn stops_the_source_once_and_keeps_it() {
        let (state, stream) = stream();
        pause_audio_stream(&stream);
        pause_audio_stream(&stream);
        assert_eq!(take_events(&state), ["stop:20"]);
        assert_eq!(stream.read().unwrap().state, AudioChannelState::Paused);
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(20)
        );
    }
}

mod play_audio_stream {
    use super::*;

    #[test]
    fn creates_and_starts_a_stream_source_with_the_stream_settings() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(1, 22_050.0);
        set_audio_stream_gain(&stream, 0.5);
        set_audio_stream_pan(&stream, -0.25);
        assert!(take_events(&state).is_empty());
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(7),
            &stream
        ));
        assert_eq!(
            take_events(&state),
            [
                "create-stream:7:1:22050:20",
                "gain:20:0.5",
                "pan:20:-0.25",
                "needs-samples:20:0:set",
                "start:20:0:0",
                "resume:7"
            ]
        );
        assert_eq!(stream.read().unwrap().state, AudioChannelState::Playing);
    }

    #[test]
    fn plays_a_muted_stream_silent() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(1, 22_050.0);
        set_audio_stream_muted(&stream, true);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(7),
            &stream
        ));
        assert_eq!(take_events(&state)[1], "gain:20:0");
    }

    #[test]
    fn refuses_a_stream_that_already_owns_a_source_and_replays_after_destroy() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(2, 44_100.0);
        let device_handle = AudioDeviceHandle(1);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            device_handle,
            &stream
        ));
        pause_audio_stream(&stream);
        take_events(&state);
        assert!(!play_audio_stream(
            &device,
            &host_stream,
            device_handle,
            &stream
        ));
        assert!(take_events(&state).is_empty());
        destroy_audio_stream(&stream);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            device_handle,
            &stream
        ));
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(21)
        );
    }

    #[test]
    fn refuses_an_empty_format_without_asking_the_host() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let device_handle = AudioDeviceHandle(1);
        for stream in [
            create_audio_stream(0, 44_100.0),
            create_audio_stream(2, 0.0),
            create_audio_stream(2, f32::NAN),
        ] {
            assert!(!play_audio_stream(
                &device,
                &host_stream,
                device_handle,
                &stream
            ));
            assert_eq!(stream.read().unwrap().state, AudioChannelState::Stopped);
        }
        assert!(take_events(&state).is_empty());
    }

    #[test]
    fn returns_false_when_the_host_refuses_the_source() {
        let (state, device) = audio_host();
        state.lock().unwrap().refuse_stream = true;
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(2, 44_100.0);
        assert!(!play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(1),
            &stream
        ));
        assert!(take_events(&state).is_empty());
        assert_eq!(
            get_audio_stream_source_handle(&stream),
            AudioSourceHandle(0)
        );
    }

    #[test]
    fn fires_the_needs_samples_signal_from_the_host_listener_at_the_low_water_length() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(2, 44_100.0);
        set_audio_stream_low_water_length(&stream, 512);
        let fired = Arc::new(Mutex::new(0));
        let counter = fired.clone();
        connect_signal(
            &stream.read().unwrap().on_needs_samples,
            Arc::new(move |_| *counter.lock().unwrap() += 1),
            None,
        );
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(7),
            &stream
        ));
        assert!(take_events(&state).contains(&"needs-samples:20:512:set".to_string()));
        trigger_audio_stream_needs_samples(&state);
        assert_eq!(*fired.lock().unwrap(), 1);
    }

    #[test]
    fn plays_without_a_needs_samples_listener_when_the_host_cannot_signal() {
        let (state, device) = audio_host();
        let mut host_stream = audio_stream_host(&state);
        host_stream.on_stream_needs_samples = None;
        let stream = create_audio_stream(2, 44_100.0);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(7),
            &stream
        ));
        assert!(state.lock().unwrap().stream_needs_samples.is_none());
    }
}

mod queue_audio_stream_samples {
    use super::*;

    #[test]
    fn forwards_whole_frames_and_refuses_a_partial_frame() {
        let (state, stream) = stream();
        assert!(queue_audio_stream_samples(&stream, &[0.1, 0.2, 0.3, 0.4]));
        assert!(!queue_audio_stream_samples(&stream, &[0.1, 0.2, 0.3]));
        assert_eq!(take_events(&state), ["queue:20:4"]);
    }
}

mod resume_audio_stream {
    use super::*;

    #[test]
    fn restarts_only_a_paused_stream() {
        let (state, stream) = stream();
        resume_audio_stream(&stream);
        pause_audio_stream(&stream);
        resume_audio_stream(&stream);
        assert_eq!(take_events(&state), ["stop:20", "start:20:0:0", "resume:1"]);
        destroy_audio_stream(&stream);
        take_events(&state);
        resume_audio_stream(&stream);
        assert!(take_events(&state).is_empty());
    }
}

mod set_audio_stream_effects {
    use super::*;

    #[test]
    fn applies_the_chain_to_the_playing_source() {
        let (state, stream) = stream();
        let chain: Vec<AudioEffectRef> = vec![create_audio_filter_effect()];
        assert!(set_audio_stream_effects(&stream, &chain));
        let source = get_audio_stream_source_handle(&stream);
        assert_eq!(
            take_events(&state),
            [format!("source-effects:{}:AudioFilterEffect", source.0)]
        );
    }

    #[test]
    fn keeps_the_chain_of_a_stopped_stream_for_its_next_play() {
        let (state, device) = audio_host();
        let host_stream = audio_stream_host(&state);
        let stream = create_audio_stream(2, 44_100.0);
        let chain: Vec<AudioEffectRef> = vec![create_audio_filter_effect()];
        assert!(!set_audio_stream_effects(&stream, &chain));
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(1),
            &stream
        ));
        let source = get_audio_stream_source_handle(&stream);
        let events = take_events(&state);
        assert!(events.contains(&format!("source-effects:{}:AudioFilterEffect", source.0)));
    }
}

mod set_audio_stream_gain {
    use super::*;

    #[test]
    fn writes_the_source_gain_unless_muted() {
        let (state, stream) = stream();
        assert_eq!(set_audio_stream_gain(&stream, 0.5), 0.5);
        set_audio_stream_muted(&stream, true);
        set_audio_stream_gain(&stream, 0.25);
        assert_eq!(take_events(&state), ["gain:20:0.5", "gain:20:0"]);
        assert_eq!(stream.read().unwrap().gain, 0.25);
    }
}

mod set_audio_stream_low_water_length {
    use super::*;

    #[test]
    fn stores_the_mark_and_re_registers_the_live_source_listener() {
        let stream = create_audio_stream(2, 44_100.0);
        assert_eq!(set_audio_stream_low_water_length(&stream, 64), 64);
        assert_eq!(stream.read().unwrap().low_water_length, 64);
        let (state, stream) = super::stream();
        assert_eq!(set_audio_stream_low_water_length(&stream, 256), 256);
        assert_eq!(take_events(&state), ["needs-samples:20:256:set"]);
        destroy_audio_stream(&stream);
        take_events(&state);
        set_audio_stream_low_water_length(&stream, 128);
        assert!(take_events(&state).is_empty());
    }
}

mod set_audio_stream_muted {
    use super::*;

    #[test]
    fn silences_and_restores_the_kept_gain() {
        let (state, stream) = stream();
        set_audio_stream_gain(&stream, 0.5);
        set_audio_stream_muted(&stream, true);
        set_audio_stream_muted(&stream, false);
        assert_eq!(
            take_events(&state),
            ["gain:20:0.5", "gain:20:0", "gain:20:0.5"]
        );
    }
}

mod set_audio_stream_pan {
    use super::*;

    #[test]
    fn clamps_and_writes_the_source_pan() {
        let (state, stream) = stream();
        assert_eq!(set_audio_stream_pan(&stream, -0.5), -0.5);
        assert_eq!(set_audio_stream_pan(&stream, 3.0), 1.0);
        assert_eq!(take_events(&state), ["pan:20:-0.5", "pan:20:1"]);
    }
}

mod set_audio_stream_source_route {
    use super::*;

    #[test]
    fn routes_the_live_source_now_and_every_replayed_source() {
        let (state, stream) = stream();
        let routed: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = routed.clone();
        set_audio_stream_source_route(
            &stream,
            Some(Arc::new(move |source: AudioSourceHandle| {
                sink.lock().unwrap().push(source.0);
            })),
        );
        let device = audio_host().1;
        let host_stream = audio_stream_host(&state);
        destroy_audio_stream(&stream);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(1),
            &stream
        ));
        assert_eq!(*routed.lock().unwrap(), vec![20, 21]);
    }

    #[test]
    fn clears_the_route_for_later_plays() {
        let (state, stream) = stream();
        let routed: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(Vec::new()));
        let sink = routed.clone();
        set_audio_stream_source_route(
            &stream,
            Some(Arc::new(move |source: AudioSourceHandle| {
                sink.lock().unwrap().push(source.0);
            })),
        );
        set_audio_stream_source_route(&stream, None);
        destroy_audio_stream(&stream);
        let device = audio_host().1;
        let host_stream = audio_stream_host(&state);
        assert!(play_audio_stream(
            &device,
            &host_stream,
            AudioDeviceHandle(1),
            &stream
        ));
        assert_eq!(*routed.lock().unwrap(), vec![20]);
    }
}
