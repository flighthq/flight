//! flight-compiler: target-native

use std::sync::{Arc, Mutex};

use flight_audio::AudioChannelState;
use flight_entity::Entity;
use flight_host::AudioDeviceHandle;

use super::*;

fn routed() -> (
    Arc<Mutex<AudioMockState>>,
    HostAudioDeviceCapability,
    Arc<Mutex<MixerMockState>>,
    HostAudioMixerCapability,
    flight_entity::Ref<AudioMixer>,
    flight_entity::Ref<AudioBus>,
    flight_entity::Ref<AudioChannel>,
) {
    let (audio_state, audio_host) = audio_host();
    let (mixer_state, mixer_host) = mixer_host();
    let mixer = create_audio_mixer(&mixer_host, AudioDeviceHandle(1), None);
    let bus = create_audio_bus();
    let channel =
        play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None).unwrap();
    route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &channel, &bus);
    return (
        audio_state,
        audio_host,
        mixer_state,
        mixer_host,
        mixer,
        bus,
        channel,
    );
}

fn routed_stream() -> (
    Arc<Mutex<AudioMockState>>,
    HostAudioDeviceCapability,
    HostAudioStreamCapability,
    Arc<Mutex<MixerMockState>>,
    HostAudioMixerCapability,
    flight_entity::Ref<AudioMixer>,
    flight_entity::Ref<AudioStream>,
) {
    let (audio_state, audio_host) = audio_host();
    let stream_host = audio_stream_host(&audio_state);
    let (mixer_state, mixer_host) = mixer_host();
    let mixer = create_audio_mixer(&mixer_host, AudioDeviceHandle(1), None);
    let bus = create_audio_bus();
    let stream = create_audio_stream(2, 48_000.0);
    route_audio_stream_to_mixer_bus(&mixer_host, &mixer, &stream, &bus);
    return (
        audio_state,
        audio_host,
        stream_host,
        mixer_state,
        mixer_host,
        mixer,
        stream,
    );
}

mod add_audio_bus_to_mixer {
    use super::*;

    #[test]
    fn creates_one_node_per_bus_identity() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        add_audio_bus_to_mixer(&host, &mixer, &bus);
        add_audio_bus_to_mixer(&host, &mixer, &bus);
        assert_eq!(
            state
                .lock()
                .unwrap()
                .events
                .iter()
                .filter(|event| event.starts_with("create-bus"))
                .count(),
            1
        );
    }

    #[test]
    fn keeps_same_handle_values_from_independent_mixers_separate() {
        let (_, first_host) = mixer_host();
        let (second_state, second_host) = mixer_host();
        let first = create_audio_mixer(&first_host, AudioDeviceHandle(1), None);
        let second = create_audio_mixer(&second_host, AudioDeviceHandle(2), None);
        let bus = create_audio_bus();
        add_audio_bus_to_mixer(&first_host, &first, &bus);
        add_audio_bus_to_mixer(&second_host, &second, &bus);
        destroy_audio_mixer(&first_host, &first);
        let guards = create_audio_mixer_guard_state();
        set_audio_bus_gain(&second_host, &guards, &bus, 0.5);
        assert_eq!(
            second_state
                .lock()
                .unwrap()
                .events
                .iter()
                .filter(|event| *event == "bus-gain:1:2:0.5")
                .count(),
            1
        );
    }
}

mod create_audio_bus {
    use super::*;

    #[test]
    fn creates_a_bus_with_default_values() {
        let bus = create_audio_bus();
        let bus = bus.read().unwrap();
        assert_eq!(
            (bus.gain, bus.muted, bus.name.as_str(), bus.pan),
            (1.0, false, "", 0.0)
        );
    }

    #[test]
    fn callers_configure_public_fields_after_construction() {
        let bus = create_audio_bus();
        {
            let mut bus = bus.write().unwrap();
            bus.gain = 0.5;
            bus.muted = true;
            bus.name = "music".to_string();
            bus.pan = -0.25;
        }
        let bus = bus.read().unwrap();
        assert_eq!(
            (bus.gain, bus.muted, bus.name.as_str(), bus.pan),
            (0.5, true, "music", -0.25)
        );
    }
}

mod create_audio_mixer {
    use super::*;

    #[test]
    fn creates_entity_identity_and_applies_muted_master_gain() {
        let (state, host) = mixer_host();
        let options = AudioMixerOptions {
            master_gain: Some(0.4),
            master_muted: Some(true),
        };
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(9), Some(&options));
        assert!(mixer.read().unwrap().entity_runtime().data.is_none());
        assert_eq!(
            (
                mixer.read().unwrap().master_gain,
                mixer.read().unwrap().master_muted
            ),
            (0.4, true)
        );
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .contains(&"create-graph:9:0".to_string())
        );
    }
}

mod destroy_audio_mixer {
    use super::*;

    #[test]
    fn stops_channels_destroys_nodes_and_graph_once() {
        let (audio_state, _, mixer_state, host, mixer, _, channel) = routed();
        destroy_audio_mixer(&host, &mixer);
        destroy_audio_mixer(&host, &mixer);
        assert_eq!(channel.read().unwrap().state, AudioChannelState::Stopped);
        assert!(
            audio_state
                .lock()
                .unwrap()
                .events
                .contains(&"destroy-source:20".to_string())
        );
        let events = mixer_state.lock().unwrap().events.clone();
        assert_eq!(
            events
                .iter()
                .filter(|event| event == &&"destroy-graph:1".to_string())
                .count(),
            1
        );
        assert!(events.contains(&"destroy-bus:1:2".to_string()));
    }
}

mod explain_audio_mixer_effect {
    use super::*;

    #[test]
    fn says_whether_the_host_applies_the_effect_and_why_not() {
        let (_, mut host) = mixer_host();
        let filter: AudioEffectRef = create_audio_filter_effect();
        let delay: AudioEffectRef = create_audio_delay_effect();
        assert_eq!(
            explain_audio_mixer_effect(&host, &filter),
            AudioEffectExplanationReason::Ready
        );
        assert_eq!(
            explain_audio_mixer_effect(&host, &delay),
            AudioEffectExplanationReason::KindUnsupported
        );
        host.set_bus_node_effects = None;
        assert_eq!(
            explain_audio_mixer_effect(&host, &filter),
            AudioEffectExplanationReason::EffectsUnsupported
        );
    }
}

mod explain_audio_mixer_spatial {
    use super::*;

    #[test]
    fn says_whether_the_host_has_both_a_listener_and_emitters() {
        let (_, mut host) = mixer_host();
        assert_eq!(
            explain_audio_mixer_spatial(&host),
            AudioMixerSpatialExplanationReason::Ready
        );
        host.set_graph_listener = None;
        assert_eq!(
            explain_audio_mixer_spatial(&host),
            AudioMixerSpatialExplanationReason::SpatialUnsupported
        );
    }
}

mod fade_audio_bus_gain {
    use super::*;

    #[test]
    fn schedules_on_member_node_and_stores_target_immediately() {
        let (_, _, state, host, mixer, bus, _) = routed();
        fade_audio_bus_gain(&host, &mixer, &bus, 0.25, 200.0);
        assert_eq!(bus.read().unwrap().gain, 0.25);
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .contains(&"bus-fade:1:2:0.25:200".to_string())
        );
        let orphan = create_audio_bus();
        fade_audio_bus_gain(&host, &mixer, &orphan, 0.7, 10.0);
        assert_eq!(orphan.read().unwrap().gain, 0.7);
    }
}

mod get_audio_bus_effects {
    use super::*;

    #[test]
    fn returns_the_chain_in_order() {
        let (_, host) = mixer_host();
        let bus = create_audio_bus();
        let filter: AudioEffectRef = create_audio_filter_effect();
        let delay: AudioEffectRef = create_audio_delay_effect();
        set_audio_bus_effects(&host, &bus, &[filter.clone(), delay.clone()]);
        let effects = get_audio_bus_effects(&bus);
        assert!(Arc::ptr_eq(&effects[0], &filter) && Arc::ptr_eq(&effects[1], &delay));
    }
}

mod get_audio_mixer_active_channels {
    use super::*;

    #[test]
    fn returns_a_detached_identity_snapshot() {
        let (_, audio_host, _, host, mixer, bus, first) = routed();
        let second =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        route_audio_channel_to_mixer_bus(&host, &mixer, &second, &bus);
        let mut out = Vec::with_capacity(4);
        out.push(second.clone());
        let capacity = out.capacity();

        get_audio_mixer_active_channels(&mut out, &mixer);
        assert_eq!(out.len(), 2);
        assert_eq!(out.capacity(), capacity);
        assert!(Arc::ptr_eq(&out[0], &first));
        assert!(Arc::ptr_eq(&out[1], &second));

        unroute_audio_channel_from_mixer_bus(&host, &mixer, &first);
        assert_eq!(out.len(), 2);
        get_audio_mixer_active_channels(&mut out, &mixer);
        assert_eq!(out.len(), 1);
        assert_eq!(out.capacity(), capacity);
        assert!(Arc::ptr_eq(&out[0], &second));

        unroute_audio_channel_from_mixer_bus(&host, &mixer, &second);
        get_audio_mixer_active_channels(&mut out, &mixer);
        assert!(out.is_empty());
        assert_eq!(out.capacity(), capacity);
    }
}

mod initialize_audio_bus {
    use super::*;

    #[test]
    fn restores_defaults_while_preserving_identity_and_mixer_membership() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        add_audio_bus_to_mixer(&host, &mixer, &bus);
        let id = flight_entity::get_entity_id(&*bus.read().unwrap());
        {
            let mut bus = bus.write().unwrap();
            flight_entity::set_entity_uid(&mut *bus, "retained-bus".to_string());
            bus.gain = 2.0;
            bus.muted = true;
            bus.name = "fx".to_string();
            bus.pan = 0.5;
            initialize_audio_bus(&mut bus);
            assert_eq!(flight_entity::get_entity_id(&*bus), id);
            assert_eq!(flight_entity::get_entity_uid(&mut *bus), "retained-bus");
            assert_eq!(
                (bus.gain, bus.muted, bus.name.as_str(), bus.pan),
                (1.0, false, "", 0.0)
            );
        }
        let guards = create_audio_mixer_guard_state();
        set_audio_bus_gain(&host, &guards, &bus, 0.25);
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .contains(&"bus-gain:1:2:0.25".to_string())
        );
    }
}

mod initialize_audio_mixer {
    use super::*;

    #[test]
    fn derives_host_graph_and_source_fields_without_replacing_entity_identity() {
        let (state, host) = mixer_host();
        let options = AudioMixerOptions {
            master_gain: Some(0.25),
            master_muted: Some(true),
        };
        let mut mixer: AudioMixer = flight_entity::allocate_entity();
        flight_entity::set_entity_uid(&mut mixer, "mixer".to_string());
        initialize_audio_mixer(&mut mixer, &host, AudioDeviceHandle(7), Some(&options));
        assert_eq!(flight_entity::get_entity_uid(&mut mixer), "mixer");
        assert_eq!((mixer.master_gain, mixer.master_muted), (0.25, true));
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .contains(&"create-graph:7:0".to_string())
        );
    }
}

mod pause_all_audio_mixer_channels {
    use super::*;

    #[test]
    fn pauses_only_playing_channels_and_releases_their_sources() {
        let (audio_state, _, _, _, mixer, _, channel) = routed();
        pause_all_audio_mixer_channels(&mixer);
        assert_eq!(channel.read().unwrap().state, AudioChannelState::Paused);
        assert!(
            audio_state
                .lock()
                .unwrap()
                .events
                .contains(&"destroy-source:20".to_string())
        );
    }
}

mod resume_all_audio_mixer_channels {
    use super::*;

    #[test]
    fn resumes_exactly_channels_the_mixer_paused_once() {
        let (_, _, _, _, mixer, _, channel) = routed();
        pause_all_audio_mixer_channels(&mixer);
        resume_all_audio_mixer_channels(&mixer);
        assert_eq!(channel.read().unwrap().state, AudioChannelState::Playing);
        pause_audio_channel(&channel);
        resume_all_audio_mixer_channels(&mixer);
        assert_eq!(channel.read().unwrap().state, AudioChannelState::Paused);
    }

    #[test]
    fn leaves_a_caller_paused_channel_paused() {
        let (_, audio_host) = audio_host();
        let (_, mixer_host) = mixer_host();
        let mixer = create_audio_mixer(&mixer_host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        let mixer_paused =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        let caller_paused =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &mixer_paused, &bus);
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &caller_paused, &bus);
        pause_audio_channel(&caller_paused);
        pause_all_audio_mixer_channels(&mixer);
        resume_all_audio_mixer_channels(&mixer);
        assert_eq!(
            mixer_paused.read().unwrap().state,
            AudioChannelState::Playing
        );
        assert_eq!(
            caller_paused.read().unwrap().state,
            AudioChannelState::Paused
        );
    }

    #[test]
    fn does_not_resume_a_channel_unrouted_or_stopped_while_paused() {
        let (_, audio_host) = audio_host();
        let (_, mixer_host) = mixer_host();
        let mixer = create_audio_mixer(&mixer_host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        let unrouted =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &unrouted, &bus);
        pause_all_audio_mixer_channels(&mixer);
        unroute_audio_channel_from_mixer_bus(&mixer_host, &mixer, &unrouted);
        resume_all_audio_mixer_channels(&mixer);
        assert_eq!(unrouted.read().unwrap().state, AudioChannelState::Paused);

        let stopped =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &stopped, &bus);
        pause_all_audio_mixer_channels(&mixer);
        stop_all_audio_mixer_channels(&mixer);
        resume_all_audio_mixer_channels(&mixer);
        assert_eq!(stopped.read().unwrap().state, AudioChannelState::Stopped);
    }
}

mod route_audio_bus_to_mixer_bus {
    use super::*;

    #[test]
    fn feeds_a_bus_into_another_adding_both_to_the_mixer() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let music = create_audio_bus();
        let group = create_audio_bus();
        assert!(route_audio_bus_to_mixer_bus(&host, &mixer, &music, &group));
        let events = state.lock().unwrap().events.clone();
        let created = events
            .iter()
            .filter(|event| event.starts_with("create-bus:1:"))
            .count();
        assert_eq!(created, 2);
        assert_eq!(events.last(), Some(&"parent:1:2:3".to_string()));
    }

    #[test]
    fn refuses_a_cycle_and_a_host_whose_buses_only_feed_the_master() {
        let (state, mut host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        assert!(!route_audio_bus_to_mixer_bus(&host, &mixer, &bus, &bus));
        host.set_bus_node_parent = None;
        let other = create_audio_bus();
        let before = state.lock().unwrap().events.len();
        assert!(!route_audio_bus_to_mixer_bus(&host, &mixer, &bus, &other));
        assert_eq!(state.lock().unwrap().events.len(), before);
    }
}

mod route_audio_channel_to_mixer_bus {
    use super::*;

    #[test]
    fn records_activity_and_reapplies_route_to_replacement_sources() {
        let (_, _, state, _, mixer, _, channel) = routed();
        pause_audio_channel(&channel);
        resume_audio_channel(&channel);
        let mut channels = Vec::new();
        get_audio_mixer_active_channels(&mut channels, &mixer);
        assert_eq!(channels.len(), 1);
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"route:1:20:2".to_string()));
        assert!(events.contains(&"route:1:21:2".to_string()));
    }

    #[test]
    fn uses_the_provider_passed_to_each_operation_not_the_constructor_provider() {
        let (_, construction_host) = mixer_host();
        let (operation_state, operation_host) = mixer_host();
        let (_, audio_host) = audio_host();
        let mixer = create_audio_mixer(&construction_host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        let channel =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        let guards = create_audio_mixer_guard_state();
        add_audio_bus_to_mixer(&operation_host, &mixer, &bus);
        set_audio_bus_gain(&operation_host, &guards, &bus, 0.5);
        set_audio_bus_muted(&operation_host, &guards, &bus, true);
        set_audio_bus_pan(&operation_host, &guards, &bus, 0.25);
        fade_audio_bus_gain(&operation_host, &mixer, &bus, 0.75, 100.0);
        set_audio_mixer_master_gain(&operation_host, &mixer, 0.4);
        set_audio_mixer_master_muted(&operation_host, &mixer, true);
        route_audio_channel_to_mixer_bus(&operation_host, &mixer, &channel, &bus);
        unroute_audio_channel_from_mixer_bus(&operation_host, &mixer, &channel);
        destroy_audio_mixer(&operation_host, &mixer);
        let events = operation_state.lock().unwrap().events.clone();
        for prefix in [
            "create-bus",
            "bus-gain",
            "bus-pan",
            "bus-fade",
            "master",
            "route",
            "unroute",
            "default",
            "destroy-bus",
            "destroy-graph",
        ] {
            assert!(
                events.iter().any(|event| event.starts_with(prefix)),
                "missing {prefix}"
            );
        }
    }
}

mod route_audio_stream_to_mixer_bus {
    use super::*;

    #[test]
    fn routes_a_live_stream_at_once_and_each_later_source_on_play() {
        let (_, audio_host, stream_host, state, _, _, stream) = routed_stream();
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .iter()
                .all(|event| !event.starts_with("route:"))
        );
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        destroy_audio_stream(&stream);
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"route:1:20:2".to_string()));
        assert!(events.contains(&"route:1:21:2".to_string()));
    }

    #[test]
    fn moves_a_playing_stream_to_the_new_bus() {
        let (_, audio_host, stream_host, state, host, mixer, stream) = routed_stream();
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        let other = create_audio_bus();
        route_audio_stream_to_mixer_bus(&host, &mixer, &stream, &other);
        let events = state.lock().unwrap().events.clone();
        assert_eq!(events.last(), Some(&"route:1:20:3".to_string()));
    }

    #[test]
    fn leaves_a_stream_unrouted_after_its_mixer_is_destroyed() {
        let (_, audio_host, stream_host, state, host, mixer, stream) = routed_stream();
        destroy_audio_mixer(&host, &mixer);
        state.lock().unwrap().events.clear();
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        assert!(state.lock().unwrap().events.is_empty());
    }
}

mod set_audio_bus_effects {
    use super::*;

    #[test]
    fn applies_the_chain_in_every_mixer_and_in_one_joined_later() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        add_audio_bus_to_mixer(&host, &mixer, &bus);
        let chain: Vec<AudioEffectRef> =
            vec![create_audio_filter_effect(), create_audio_delay_effect()];
        assert!(set_audio_bus_effects(&host, &bus, &chain));
        let later = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        add_audio_bus_to_mixer(&host, &later, &bus);
        let events = state.lock().unwrap().events.clone();
        let applied: Vec<&String> = events
            .iter()
            .filter(|event| event.starts_with("effects:"))
            .collect();
        assert_eq!(applied.len(), 2);
        assert!(
            applied
                .iter()
                .all(|event| event.ends_with(":AudioFilterEffect,AudioDelayEffect"))
        );
    }

    #[test]
    fn stores_the_chain_but_returns_false_when_the_host_applies_no_effects() {
        let (_, mut host) = mixer_host();
        host.set_bus_node_effects = None;
        let bus = create_audio_bus();
        let chain: Vec<AudioEffectRef> = vec![create_audio_filter_effect()];
        assert!(!set_audio_bus_effects(&host, &bus, &chain));
        assert_eq!(get_audio_bus_effects(&bus).len(), 1);
    }
}

mod set_audio_bus_gain {
    use super::*;

    #[test]
    fn updates_every_membership_through_the_provider_passed_to_the_write() {
        let (_, first_host) = mixer_host();
        let first_mixer = create_audio_mixer(&first_host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        add_audio_bus_to_mixer(&first_host, &first_mixer, &bus);
        let (second_state, second_host) = mixer_host();
        let guards = create_audio_mixer_guard_state();
        assert_eq!(set_audio_bus_gain(&second_host, &guards, &bus, 0.4), 0.4);
        assert!(
            second_state
                .lock()
                .unwrap()
                .events
                .contains(&"bus-gain:1:2:0.4".to_string())
        );
    }
}

mod set_audio_bus_mixer_guard {
    use super::*;

    #[test]
    fn reports_each_unmixed_operation_and_is_silent_after_uninstall() {
        let (_, host) = mixer_host();
        let guards = create_audio_mixer_guard_state();
        let bus = create_audio_bus();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = seen.clone();
        set_audio_bus_mixer_guard(
            &guards,
            Some(Arc::new(move |operation, _bus| {
                captured.lock().unwrap().push(operation)
            })),
        );
        set_audio_bus_gain(&host, &guards, &bus, 0.5);
        set_audio_bus_muted(&host, &guards, &bus, true);
        set_audio_bus_pan(&host, &guards, &bus, 0.2);
        set_audio_bus_mixer_guard(&guards, None);
        set_audio_bus_gain(&host, &guards, &bus, 0.6);
        assert_eq!(
            *seen.lock().unwrap(),
            vec![
                AudioBusMixerOperation::Gain,
                AudioBusMixerOperation::Mute,
                AudioBusMixerOperation::Pan
            ]
        );
    }
}

mod set_audio_bus_muted {
    use super::*;

    #[test]
    fn pushes_zero_then_restores_stored_gain() {
        let (_, _, state, host, _, bus, _) = routed();
        let guards = create_audio_mixer_guard_state();
        set_audio_bus_gain(&host, &guards, &bus, 0.3);
        set_audio_bus_muted(&host, &guards, &bus, true);
        set_audio_bus_muted(&host, &guards, &bus, false);
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"bus-gain:1:2:0".to_string()));
        assert_eq!(
            events
                .iter()
                .filter(|event| *event == "bus-gain:1:2:0.3")
                .count(),
            2
        );
    }
}

mod set_audio_bus_pan {
    use super::*;

    #[test]
    fn passes_signaling_nan_through_with_its_payload_bits() {
        let (_, _, _, host, _, bus, _) = routed();
        let guards = create_audio_mixer_guard_state();
        let signaling = f32::from_bits(0x7fa0_0001);
        assert_eq!(
            set_audio_bus_pan(&host, &guards, &bus, signaling).to_bits(),
            0x7fa0_0001
        );
        assert_eq!(bus.read().unwrap().pan.to_bits(), 0x7fa0_0001);
    }

    #[test]
    fn clamps_and_pushes_pan_to_each_node() {
        let (_, _, state, host, _, bus, _) = routed();
        let guards = create_audio_mixer_guard_state();
        assert_eq!(set_audio_bus_pan(&host, &guards, &bus, 4.0), 1.0);
        assert!(
            state
                .lock()
                .unwrap()
                .events
                .contains(&"bus-pan:1:2:1".to_string())
        );
    }
}

mod set_audio_bus_send {
    use super::*;

    #[test]
    fn copies_a_bus_into_another_adding_both_to_the_mixer() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let dry = create_audio_bus();
        let aux = create_audio_bus();
        assert!(set_audio_bus_send(&host, &mixer, &dry, &aux, 0.25));
        let events = state.lock().unwrap().events.clone();
        let created = events
            .iter()
            .filter(|event| event.starts_with("create-bus:1:"))
            .count();
        assert_eq!(created, 2);
        assert_eq!(events.last(), Some(&"send:1:2:3:0.25".to_string()));
        // A negative or non-finite gain reaches the host as 0, which removes the send.
        assert!(set_audio_bus_send(&host, &mixer, &dry, &aux, f32::NAN));
        assert_eq!(
            state.lock().unwrap().events.last(),
            Some(&"send:1:2:3:0".to_string())
        );
        assert!(set_audio_bus_send(&host, &mixer, &dry, &aux, -1.0));
        assert_eq!(
            state.lock().unwrap().events.last(),
            Some(&"send:1:2:3:0".to_string())
        );
    }

    #[test]
    fn refuses_a_cycle_a_destroyed_mixer_and_a_host_with_no_sends() {
        let (state, mut host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        assert!(!set_audio_bus_send(&host, &mixer, &bus, &bus, 1.0));
        let other = create_audio_bus();
        destroy_audio_mixer(&host, &mixer);
        assert!(!set_audio_bus_send(&host, &mixer, &bus, &other, 1.0));
        host.set_bus_node_send = None;
        let live = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let before = state.lock().unwrap().events.len();
        assert!(!set_audio_bus_send(&host, &live, &bus, &other, 1.0));
        assert_eq!(state.lock().unwrap().events.len(), before);
    }
}

mod set_audio_channel_emitter {
    use super::*;

    #[test]
    fn positions_the_channel_only_from_the_next_update() {
        let (_, _, state, host, mixer, _, channel) = routed();
        let emitter = create_audio_emitter();
        emitter.write().unwrap().x = 2.0;
        set_audio_channel_emitter(&mixer, &channel, Some(&emitter));
        let events = state.lock().unwrap().events.clone();
        assert!(!events.iter().any(|event| event.starts_with("emitter:")));
        assert!(update_audio_mixer(&host, &mixer, &create_audio_listener()));
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"emitter:1:20:2,0,0".to_string()));
    }
}

mod set_audio_channel_send {
    use super::*;

    #[test]
    fn requires_a_host_send_and_passes_the_live_source() {
        let (_, _, _, mut host, mixer, bus, channel) = routed();
        assert!(!set_audio_channel_send(&host, &mixer, &channel, &bus, 0.5));
        host.set_source_send = Some(Arc::new(|graph, source, _, gain| {
            graph.0 == 1 && source.0 == 20 && gain == 0.5
        }));
        assert!(set_audio_channel_send(&host, &mixer, &channel, &bus, 0.5));
    }
}

mod set_audio_mixer_master_gain {
    use super::*;

    #[test]
    fn updates_graph_and_preserves_zero_while_muted() {
        let (_, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        assert_eq!(set_audio_mixer_master_gain(&host, &mixer, 0.2), 0.2);
        set_audio_mixer_master_muted(&host, &mixer, true);
        assert_eq!(set_audio_mixer_master_gain(&host, &mixer, 0.8), 0.8);
    }
}

mod set_audio_mixer_master_muted {
    use super::*;

    #[test]
    fn mutes_to_zero_and_unmutes_to_stored_gain() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        set_audio_mixer_master_gain(&host, &mixer, 0.6);
        assert!(set_audio_mixer_master_muted(&host, &mixer, true));
        assert!(!set_audio_mixer_master_muted(&host, &mixer, false));
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"master:1:0".to_string()));
        assert!(events.contains(&"master:1:0.6".to_string()));
    }
}

mod set_audio_stream_emitter {
    use super::*;

    #[test]
    fn positions_the_playing_stream_on_update() {
        let (_, audio_host, stream_host, state, host, mixer, stream) = routed_stream();
        let emitter = create_audio_emitter();
        set_audio_stream_emitter(&mixer, &stream, Some(&emitter));
        // Not yet playing, so the stream has no source to position.
        assert!(update_audio_mixer(&host, &mixer, &create_audio_listener()));
        let events = state.lock().unwrap().events.clone();
        assert!(!events.iter().any(|event| event.starts_with("emitter:")));
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        let source = get_audio_stream_source_handle(&stream);
        assert!(update_audio_mixer(&host, &mixer, &create_audio_listener()));
        assert_eq!(
            state.lock().unwrap().events.last(),
            Some(&"update:1".to_string())
        );
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&format!("emitter:1:{}:0,0,0", source.0)));
    }
}

mod set_audio_stream_send {
    use super::*;

    #[test]
    fn requires_a_live_stream_and_sanitizes_gain() {
        let (_, device, streams, _, mut host, mixer, stream) = routed_stream();
        let bus = create_audio_bus();
        host.set_source_send = Some(Arc::new(|_, source, _, gain| source.0 != 0 && gain == 0.0));
        assert!(!set_audio_stream_send(&host, &mixer, &stream, &bus, 0.0));
        assert!(play_audio_stream(
            &device,
            &streams,
            AudioDeviceHandle(1),
            &stream
        ));
        assert!(set_audio_stream_send(
            &host,
            &mixer,
            &stream,
            &bus,
            f32::NAN
        ));
    }
}

mod stop_all_audio_mixer_channels {
    use super::*;

    #[test]
    fn stops_underlying_sources_and_clears_active_snapshot() {
        let (audio_state, _, _, _, mixer, _, channel) = routed();
        stop_all_audio_mixer_channels(&mixer);
        assert_eq!(channel.read().unwrap().state, AudioChannelState::Stopped);
        let mut channels = Vec::new();
        get_audio_mixer_active_channels(&mut channels, &mixer);
        assert!(channels.is_empty());
        assert!(
            audio_state
                .lock()
                .unwrap()
                .events
                .contains(&"destroy-source:20".to_string())
        );
    }

    #[test]
    fn stops_every_routed_channel() {
        let (_, audio_host) = audio_host();
        let (_, mixer_host) = mixer_host();
        let mixer = create_audio_mixer(&mixer_host, AudioDeviceHandle(1), None);
        let bus = create_audio_bus();
        let first = play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
            .unwrap();
        let second =
            play_audio_resource(&audio_host, AudioDeviceHandle(1), &audio_resource(), None)
                .unwrap();
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &first, &bus);
        route_audio_channel_to_mixer_bus(&mixer_host, &mixer, &second, &bus);
        stop_all_audio_mixer_channels(&mixer);
        assert_eq!(first.read().unwrap().state, AudioChannelState::Stopped);
        assert_eq!(second.read().unwrap().state, AudioChannelState::Stopped);
    }
}

mod unroute_audio_bus_from_mixer_bus {
    use super::*;

    #[test]
    fn feeds_the_bus_back_into_the_master() {
        let (state, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        let music = create_audio_bus();
        let group = create_audio_bus();
        assert!(route_audio_bus_to_mixer_bus(&host, &mixer, &music, &group));
        assert!(unroute_audio_bus_from_mixer_bus(&host, &mixer, &music));
        let events = state.lock().unwrap().events.clone();
        assert_eq!(events.last(), Some(&"parent:1:2:master".to_string()));
    }

    #[test]
    fn returns_false_for_a_bus_not_in_the_mixer() {
        let (_, host) = mixer_host();
        let mixer = create_audio_mixer(&host, AudioDeviceHandle(1), None);
        assert!(!unroute_audio_bus_from_mixer_bus(
            &host,
            &mixer,
            &create_audio_bus()
        ));
    }
}

mod unroute_audio_channel_from_mixer_bus {
    use super::*;

    #[test]
    fn removes_activity_and_routes_the_live_source_to_default() {
        let (_, _, state, host, mixer, _, channel) = routed();
        unroute_audio_channel_from_mixer_bus(&host, &mixer, &channel);
        let mut channels = Vec::new();
        get_audio_mixer_active_channels(&mut channels, &mixer);
        assert!(channels.is_empty());
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"unroute:1:20".to_string()));
        assert!(events.contains(&"default:1:20".to_string()));
    }
}

mod unroute_audio_stream_from_mixer_bus {
    use super::*;

    #[test]
    fn returns_the_live_source_to_default_and_forgets_the_bus() {
        let (_, audio_host, stream_host, state, host, mixer, stream) = routed_stream();
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        unroute_audio_stream_from_mixer_bus(&host, &mixer, &stream);
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"unroute:1:20".to_string()));
        assert!(events.contains(&"default:1:20".to_string()));
        destroy_audio_stream(&stream);
        state.lock().unwrap().events.clear();
        assert!(play_audio_stream(
            &audio_host,
            &stream_host,
            AudioDeviceHandle(1),
            &stream
        ));
        assert!(state.lock().unwrap().events.is_empty());
    }

    #[test]
    fn ignores_a_stream_the_mixer_never_routed() {
        let (_, _, state, host, mixer, _, _) = routed();
        let stream = create_audio_stream(1, 8_000.0);
        state.lock().unwrap().events.clear();
        unroute_audio_stream_from_mixer_bus(&host, &mixer, &stream);
        assert!(state.lock().unwrap().events.is_empty());
    }

    #[test]
    fn forgets_the_bus_of_a_stopped_stream_without_touching_the_host() {
        let (_, _, _, state, host, mixer, stream) = routed_stream();
        state.lock().unwrap().events.clear();
        unroute_audio_stream_from_mixer_bus(&host, &mixer, &stream);
        assert!(state.lock().unwrap().events.is_empty());
    }
}

mod update_audio_mixer {
    use super::*;

    #[test]
    fn places_the_listener_then_each_emitter_as_it_stands_then_steps_the_engine() {
        let (_, _, state, host, mixer, _, channel) = routed();
        let emitter = create_audio_emitter();
        {
            let mut emitter = emitter.write().unwrap();
            emitter.x = 1.0;
            emitter.y = 2.0;
            emitter.z = 3.0;
        }
        set_audio_channel_emitter(&mixer, &channel, Some(&emitter));
        let listener = create_audio_listener();
        listener.write().unwrap().x = 4.0;
        let before = state.lock().unwrap().events.len();
        assert!(update_audio_mixer(&host, &mixer, &listener));
        let events = state.lock().unwrap().events[before..].to_vec();
        assert_eq!(
            events,
            vec!["listener:1:4,0,0", "emitter:1:20:1,2,3", "update:1"]
        );
        // The emitter is shared, so moving it moves the channel on the next update.
        emitter.write().unwrap().x = 7.0;
        assert!(update_audio_mixer(&host, &mixer, &listener));
        let events = state.lock().unwrap().events.clone();
        assert!(events.contains(&"emitter:1:20:7,2,3".to_string()));
    }

    #[test]
    fn unpositions_a_voice_once_after_its_emitter_is_taken_away() {
        let (_, _, state, host, mixer, _, channel) = routed();
        let listener = create_audio_listener();
        set_audio_channel_emitter(&mixer, &channel, Some(&create_audio_emitter()));
        assert!(update_audio_mixer(&host, &mixer, &listener));
        set_audio_channel_emitter(&mixer, &channel, None);
        assert!(update_audio_mixer(&host, &mixer, &listener));
        let count = |state: &Arc<Mutex<MixerMockState>>| {
            return state
                .lock()
                .unwrap()
                .events
                .iter()
                .filter(|event| *event == "emitter:1:20:none")
                .count();
        };
        assert_eq!(count(&state), 1);
        assert!(update_audio_mixer(&host, &mixer, &listener));
        assert_eq!(count(&state), 1);
    }

    #[test]
    fn skips_a_stopped_voice() {
        let (_, _, state, host, mixer, _, channel) = routed();
        set_audio_channel_emitter(&mixer, &channel, Some(&create_audio_emitter()));
        stop_audio_channel(&channel);
        assert!(update_audio_mixer(&host, &mixer, &create_audio_listener()));
        let events = state.lock().unwrap().events.clone();
        assert!(!events.iter().any(|event| event.starts_with("emitter:")));
    }

    #[test]
    fn refuses_a_host_that_does_not_position_sound_and_a_destroyed_mixer() {
        let (_, _, state, mut host, mixer, _, channel) = routed();
        set_audio_channel_emitter(&mixer, &channel, Some(&create_audio_emitter()));
        let listener = create_audio_listener();
        let spatial = host.clone();
        host.set_source_emitter = None;
        let before = state.lock().unwrap().events.len();
        assert!(!update_audio_mixer(&host, &mixer, &listener));
        assert_eq!(state.lock().unwrap().events.len(), before);
        destroy_audio_mixer(&spatial, &mixer);
        let before = state.lock().unwrap().events.len();
        assert!(!update_audio_mixer(&spatial, &mixer, &listener));
        assert_eq!(state.lock().unwrap().events.len(), before);
    }
}
