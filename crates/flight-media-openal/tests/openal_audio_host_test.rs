use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

use flight_audio_effects::{
    AudioEffectRef, create_audio_delay_effect, create_audio_filter_effect,
    create_audio_reverb_effect,
};
use flight_entity::Ref;
use flight_host::{AudioDeviceHandle, AudioSourceHandle};
use flight_media::{AudioDistanceModel, create_audio_emitter, create_audio_listener};

use super::*;

const AL_AUXILIARY_SEND_FILTER_SLOT: i32 = 0;
const AL_EAXREVERB_REFLECTIONS_DELAY: i32 = 0x000A;
const AL_FORMAT_STEREO_FLOAT32: i32 = 0x10011;
const AL_GAIN: i32 = 0x100A;
const AL_INVERSE_DISTANCE_CLAMPED: i32 = 0xD002;
const AL_LINEAR_DISTANCE_CLAMPED: i32 = 0xD004;
const AL_MAX_DISTANCE: i32 = 0x1023;
const AL_ORIENTATION: i32 = 0x100F;
const AL_PITCH: i32 = 0x1003;
const AL_POSITION: i32 = 0x1004;
const AL_ROLLOFF_FACTOR: i32 = 0x1021;
const AL_SEC_OFFSET: i32 = 0x1024;
const AL_SOURCE_DISTANCE_MODEL: i32 = 0x0200;
const AL_SOURCE_RELATIVE: i32 = 0x0202;
const AL_SOURCE_SPATIALIZE_SOFT: i32 = 0x1214;
const AL_STOPPED: i32 = 0x1014;

mod create_openal_audio_host {
    use super::*;

    #[test]
    fn opens_the_named_output_at_the_requested_rate_with_four_sends() {
        let api = create_mock_openal_api();
        let host = create_openal_audio_host(&api, Some("Headphones"));
        let device = get_openal_audio_host_capabilities(&host)
            .device
            .clone()
            .unwrap();
        let handle = (device.create_device)(44_100.0);
        assert_ne!(handle, AudioDeviceHandle(0));
        with_mock(|mock| {
            assert_eq!(mock.opened_names, vec![Some("Headphones".to_string())]);
            assert_eq!(mock.context_attributes, vec![0x20003, 4, 0x1007, 44_100]);
            assert!(mock.enabled.contains(&AL_SOURCE_DISTANCE_MODEL));
        });
    }

    #[test]
    fn returns_the_zero_device_when_the_output_will_not_open() {
        let api = create_mock_openal_api();
        with_mock(|mock| mock.open_fails = true);
        let host = create_openal_audio_host(&api, None);
        let device = get_openal_audio_host_capabilities(&host)
            .device
            .clone()
            .unwrap();
        assert_eq!((device.create_device)(48_000.0), AudioDeviceHandle(0));
    }
}

mod destroy_openal_audio_host {
    use super::*;

    #[test]
    fn closes_every_device_and_fails_closed_afterwards() {
        let engine = create_engine();
        let device = engine.device.clone();
        destroy_openal_audio_host(&engine.host);
        assert_eq!(with_mock(|mock| mock.closed_devices), 1);
        assert_eq!((device.create_device)(48_000.0), AudioDeviceHandle(0));
    }
}

mod explain_openal_audio_device {
    use super::*;

    #[test]
    fn reports_ready_and_closes_the_probe() {
        let api = create_mock_openal_api();
        assert_eq!(
            explain_openal_audio_device(&api, None),
            OpenAlAudioDeviceExplanationReason::Ready
        );
        assert_eq!(with_mock(|mock| mock.closed_devices), 1);
    }

    #[test]
    fn reports_an_output_that_will_not_open() {
        let api = create_mock_openal_api();
        with_mock(|mock| mock.open_fails = true);
        assert_eq!(
            explain_openal_audio_device(&api, Some("Missing")),
            OpenAlAudioDeviceExplanationReason::DeviceUnavailable
        );
    }

    #[test]
    fn reports_a_context_without_float_buffers() {
        let api = create_mock_openal_api();
        with_mock(|mock| mock.al_extensions.remove("AL_EXT_FLOAT32"));
        assert_eq!(
            explain_openal_audio_device(&api, None),
            OpenAlAudioDeviceExplanationReason::ExtensionMissing
        );
    }
}

mod get_openal_audio_host_capabilities {
    use super::*;

    #[test]
    fn fills_device_stream_and_mixer_with_the_reverbs_as_bus_effects() {
        let engine = create_engine();
        let capabilities = get_openal_audio_host_capabilities(&engine.host);
        assert!(capabilities.codec.is_none());
        assert!(engine.device.set_source_effects.is_none());
        assert!(engine.device.suspend_device.is_some());
        let supported = engine.mixer.is_effect_kind_supported.as_ref().unwrap();
        assert!(supported("AudioReverbEffect"));
        assert!(supported(OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND));
        assert!(!supported("AudioFilterEffect"));
        assert!(!supported("AudioDelayEffect"));
        assert!(!supported("AudioCompressorEffect"));
    }

    #[test]
    fn mixes_a_voice_at_the_product_of_its_path_and_the_master() {
        let engine = create_engine();
        let graph = create_graph(&engine, 0.8);
        let music = create_bus(&engine, graph, 0.5);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, music);
        assert!((get_direct_gain(name) - 0.4).abs() < 1.0e-6);
        (engine.device.set_source_gain)(source, 0.25);
        assert_eq!(get_mock_source(name).0[&AL_GAIN], 0.25);
    }

    #[test]
    fn adds_a_send_path_to_the_direct_level() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let dry = create_bus(&engine, graph, 0.5);
        let aux = create_bus(&engine, graph, 0.4);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, dry);
        assert!((engine.mixer.set_bus_node_send.as_ref().unwrap())(
            graph, dry, aux, 0.5
        ));
        // 0.5 * (1 + 0.5 * 0.4)
        assert!((get_direct_gain(name) - 0.6).abs() < 1.0e-6);
        assert!(!(engine.mixer.set_bus_node_send.as_ref().unwrap())(
            graph, dry, dry, 0.5
        ));
        assert!(!(engine.mixer.set_bus_node_send.as_ref().unwrap())(
            graph, aux, dry, 0.5
        ));
    }

    #[test]
    fn splits_a_shared_reverb_into_dry_and_wet_shares_by_its_mix() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let room = create_bus(&engine, graph, 0.5);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, room);
        let reverb = create_audio_reverb_effect();
        reverb.write().unwrap().mix = 0.25;
        reverb.write().unwrap().pre_delay = 0.5;
        let effect: AudioEffectRef = reverb;
        assert!(set_effects(&engine, graph, room, &[effect]));
        assert!((get_direct_gain(name) - 0.375).abs() < 1.0e-6);
        let (slot, wet) = get_send(name, AL_AUXILIARY_SEND_FILTER_SLOT);
        assert!((wet - 0.125).abs() < 1.0e-6);
        with_mock(|mock| {
            let effect = mock.slots[&(slot as u32)] as u32;
            // The reflections delay stops at 0.3 s.
            assert_eq!(mock.effects[&effect][&AL_EAXREVERB_REFLECTIONS_DELAY], 0.3);
        });
        assert!(set_effects(&engine, graph, room, &[]));
        assert_eq!(get_direct_gain(name), 0.5);
        assert!(with_mock(|mock| mock
            .deleted_slots
            .contains(&(slot as u32))));
    }

    #[test]
    fn leaves_out_unsupported_kinds_and_refuses_a_second_effect_on_a_path() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let child = create_bus(&engine, graph, 1.0);
        let parent = create_bus(&engine, graph, 1.0);
        let filter: AudioEffectRef = create_audio_filter_effect();
        let delay: AudioEffectRef = create_audio_delay_effect();
        let reverb: AudioEffectRef = create_audio_reverb_effect();
        let second: AudioEffectRef = create_audio_reverb_effect();
        assert!(set_effects(&engine, graph, child, &[filter.clone(), delay]));
        assert!(!set_effects(
            &engine,
            graph,
            child,
            &[reverb.clone(), second.clone()]
        ));
        assert!(set_effects(&engine, graph, child, &[filter, reverb]));
        assert!(set_effects(&engine, graph, parent, &[second]));
        let set_parent = engine.mixer.set_bus_node_parent.as_ref().unwrap();
        assert!(!set_parent(graph, child, Some(parent)));
        assert!(!set_parent(graph, child, Some(child)));
    }

    #[test]
    fn pans_an_unpositioned_voice_around_the_listener_with_its_bus_pan_added() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let bus = (engine.mixer.create_bus_node)(graph, 1.0, 0.5);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, bus);
        (engine.device.set_source_pan)(source, 0.5);
        let (floats, vectors, ints) = get_mock_source(name);
        assert_eq!(ints[&AL_SOURCE_RELATIVE], 1);
        assert_eq!(floats[&AL_ROLLOFF_FACTOR], 0.0);
        let position = vectors[&AL_POSITION];
        assert!((position[0] - 1.0).abs() < 1.0e-6);
        assert!(position[2].abs() < 1.0e-6);
    }

    #[test]
    fn places_a_positioned_voice_with_the_shared_distance_laws() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let (source, name) = create_mono_source(&engine);
        let emitter = create_audio_emitter();
        {
            let mut emitter = emitter.write().unwrap();
            emitter.x = 3.0;
            emitter.distance_model = AudioDistanceModel::Linear;
            emitter.max_distance = 50.0;
            emitter.rolloff = 2.0;
        }
        let set_emitter = engine.mixer.set_source_emitter.as_ref().unwrap();
        assert!(set_emitter(graph, source, Some(&emitter.read().unwrap())));
        let (floats, vectors, ints) = get_mock_source(name);
        assert_eq!(ints[&AL_SOURCE_RELATIVE], 0);
        assert_eq!(ints[&AL_SOURCE_DISTANCE_MODEL], AL_LINEAR_DISTANCE_CLAMPED);
        assert_eq!(floats[&AL_MAX_DISTANCE], 50.0);
        assert_eq!(floats[&AL_ROLLOFF_FACTOR], 1.0);
        assert_eq!(vectors[&AL_POSITION], [3.0, 0.0, 0.0]);
        emitter.write().unwrap().distance_model = AudioDistanceModel::Inverse;
        assert!(set_emitter(graph, source, Some(&emitter.read().unwrap())));
        let (floats, _, ints) = get_mock_source(name);
        assert_eq!(ints[&AL_SOURCE_DISTANCE_MODEL], AL_INVERSE_DISTANCE_CLAMPED);
        assert_eq!(floats[&AL_MAX_DISTANCE], f32::MAX);
        assert!(set_emitter(graph, source, None));
        assert_eq!(get_mock_source(name).2[&AL_SOURCE_RELATIVE], 1);
    }

    #[test]
    fn spatializes_a_positioned_stereo_voice() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let left: Ref<Box<[f32]>> = Arc::new(RwLock::new(vec![0.1f32; 4].into_boxed_slice()));
        let right: Ref<Box<[f32]>> = Arc::new(RwLock::new(vec![0.2f32; 4].into_boxed_slice()));
        let buffer = (engine.device.create_buffer)(engine.handle, 2, 4, 48_000.0, &[left, right]);
        let source = (engine.device.create_source)(engine.handle, buffer);
        let name = get_newest_mock_source();
        let emitter = create_audio_emitter();
        assert!((engine.mixer.set_source_emitter.as_ref().unwrap())(
            graph,
            source,
            Some(&emitter.read().unwrap())
        ));
        assert_eq!(get_mock_source(name).2[&AL_SOURCE_SPATIALIZE_SOFT], 1);
        with_mock(|mock| {
            let (format, samples, rate) = mock.buffers.values().next().unwrap().clone();
            assert_eq!((format, rate), (AL_FORMAT_STEREO_FLOAT32, 48_000));
            assert_eq!(&samples[..4], &[0.1, 0.2, 0.1, 0.2]);
        });
    }

    #[test]
    fn sets_the_shared_listener_position_and_orientation() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let listener = create_audio_listener();
        listener.write().unwrap().x = 2.0;
        assert!((engine.mixer.set_graph_listener.as_ref().unwrap())(
            graph,
            &listener.read().unwrap()
        ));
        with_mock(|mock| {
            assert_eq!(mock.listener_f3[&AL_POSITION], [2.0, 0.0, 0.0]);
            assert_eq!(
                mock.listener_fv[&AL_ORIENTATION],
                vec![0.0, 0.0, -1.0, 0.0, 1.0, 0.0]
            );
        });
    }

    #[test]
    fn plays_a_voice_from_its_offset_at_its_rate() {
        let engine = create_engine();
        let (source, name) = create_mono_source(&engine);
        (engine.device.set_source_playback_rate)(source, 1.5);
        (engine.device.start_source)(source, 0.25, 0.0);
        let (floats, _, _) = get_mock_source(name);
        assert_eq!(floats[&AL_PITCH], 1.5);
        assert_eq!(floats[&AL_SEC_OFFSET], 0.25);
        assert_eq!(with_mock(|mock| mock.sources[&name].state), 0x1012);
    }

    #[test]
    fn suspends_and_resumes_the_device_clock() {
        let engine = create_engine();
        with_mock(|mock| mock.clock_ns = 1_500_000_000);
        assert_eq!((engine.device.get_device_time)(engine.handle), 1.5);
        (engine.device.suspend_device.as_ref().unwrap())(engine.handle);
        (engine.device.resume_device)(engine.handle);
        assert_eq!(with_mock(|mock| (mock.pauses, mock.resumes)), (1, 1));
    }

    #[test]
    fn queues_whole_frames_of_a_stream_as_its_first_two_channels() {
        let engine = create_engine();
        let source = (engine.stream.create_stream_source)(engine.handle, 3, 48_000.0);
        assert_ne!(source, AudioSourceHandle(0));
        assert!(!(engine.stream.queue_stream_samples)(source, &[0.1, 0.2]));
        assert!((engine.stream.queue_stream_samples)(
            source,
            &[0.1, 0.2, 0.3, 0.4, 0.5, 0.6]
        ));
        assert_eq!((engine.stream.get_stream_pending_length)(source), 2);
        assert_eq!((engine.stream.get_stream_position)(source), 0);
        with_mock(|mock| {
            let (format, samples, _) = mock.buffers.values().last().unwrap().clone();
            assert_eq!(format, AL_FORMAT_STEREO_FLOAT32);
            assert_eq!(samples, vec![0.1, 0.2, 0.4, 0.5]);
        });
    }
}

mod list_openal_output_devices {
    use super::*;

    #[test]
    fn lists_every_output_openal_soft_enumerates() {
        let api = create_mock_openal_api();
        assert_eq!(
            list_openal_output_devices(&api),
            vec!["Speakers".to_string(), "Headphones".to_string()]
        );
    }
}

mod pump_openal_audio_host {
    use super::*;

    #[test]
    fn runs_the_ended_listener_once_a_voice_stops() {
        let engine = create_engine();
        let (source, name) = create_mono_source(&engine);
        let ended = Arc::new(AtomicUsize::new(0));
        let counter = ended.clone();
        (engine.device.on_source_ended)(
            source,
            Some(Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })),
        );
        (engine.device.start_source)(source, 0.0, 0.0);
        pump_openal_audio_host(&engine.host);
        assert_eq!(ended.load(Ordering::SeqCst), 0);
        with_mock(|mock| mock.sources.get_mut(&name).unwrap().state = AL_STOPPED);
        pump_openal_audio_host(&engine.host);
        pump_openal_audio_host(&engine.host);
        assert_eq!(ended.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn stops_a_voice_at_the_end_of_its_duration() {
        let engine = create_engine();
        let (source, name) = create_mono_source(&engine);
        (engine.device.start_source)(source, 0.1, 0.2);
        with_mock(|mock| {
            mock.sources
                .get_mut(&name)
                .unwrap()
                .f
                .insert(AL_SEC_OFFSET, 0.35);
        });
        pump_openal_audio_host(&engine.host);
        assert_eq!(with_mock(|mock| mock.sources[&name].state), AL_STOPPED);
    }

    #[test]
    fn releases_played_stream_buffers_and_asks_once_for_more() {
        let engine = create_engine();
        let source = (engine.stream.create_stream_source)(engine.handle, 1, 48_000.0);
        let name = get_newest_mock_source();
        let asked = Arc::new(AtomicUsize::new(0));
        let counter = asked.clone();
        (engine.stream.on_stream_needs_samples.as_ref().unwrap())(
            source,
            2,
            Some(Arc::new(move || {
                counter.fetch_add(1, Ordering::SeqCst);
            })),
        );
        assert!((engine.stream.queue_stream_samples)(
            source,
            &[0.1, 0.2, 0.3]
        ));
        assert!((engine.stream.queue_stream_samples)(source, &[0.4, 0.5]));
        (engine.device.start_source)(source, 0.0, 0.0);
        pump_openal_audio_host(&engine.host);
        assert_eq!(asked.load(Ordering::SeqCst), 0);
        with_mock(|mock| mock.sources.get_mut(&name).unwrap().processed = 1);
        pump_openal_audio_host(&engine.host);
        pump_openal_audio_host(&engine.host);
        assert_eq!((engine.stream.get_stream_position)(source), 3);
        assert_eq!((engine.stream.get_stream_pending_length)(source), 2);
        assert_eq!(asked.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn advances_a_bus_fade_on_the_device_clock() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let bus = create_bus(&engine, graph, 1.0);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, bus);
        (engine.mixer.fade_bus_node_gain)(graph, bus, 0.0, 1_000.0);
        with_mock(|mock| mock.clock_ns = 500_000_000);
        pump_openal_audio_host(&engine.host);
        assert!((get_direct_gain(name) - 0.5).abs() < 1.0e-6);
        with_mock(|mock| mock.clock_ns = 2_000_000_000);
        (engine.mixer.update_mixer_graph.as_ref().unwrap())(graph);
        assert_eq!(get_direct_gain(name), 0.0);
    }
}
