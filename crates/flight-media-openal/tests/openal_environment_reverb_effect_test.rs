use flight_audio_effects::AudioEffectRef;

use super::*;

const AL_AUXILIARY_SEND_FILTER_SLOT: i32 = 0;
const AL_EAXREVERB_DECAY_TIME: i32 = 0x0006;
const AL_EAXREVERB_GAIN: i32 = 0x0003;
const AL_EFFECT_EAXREVERB: i32 = 0x8000;

mod create_openal_environment_reverb_effect {
    use super::*;

    #[test]
    fn sets_the_full_room_on_a_bus_and_keeps_the_dry_signal() {
        let engine = create_engine();
        let graph = create_graph(&engine, 1.0);
        let bus = create_bus(&engine, graph, 1.0);
        let (source, name) = create_mono_source(&engine);
        (engine.mixer.route_source_to_bus)(graph, source, bus);
        let room = create_openal_environment_reverb_effect();
        room.write().unwrap().decay_time = 3.0;
        let effect: AudioEffectRef = room;
        assert!(set_effects(&engine, graph, bus, &[effect]));
        assert_eq!(get_direct_gain(name), 1.0);
        let (slot, level) = get_send(name, AL_AUXILIARY_SEND_FILTER_SLOT);
        assert_ne!(slot, 0);
        assert_eq!(level, 1.0);
        with_mock(|mock| {
            let effect = mock.slots[&(slot as u32)] as u32;
            assert_eq!(mock.effect_types[&effect], AL_EFFECT_EAXREVERB);
            assert_eq!(mock.effects[&effect][&AL_EAXREVERB_DECAY_TIME], 3.0);
            assert_eq!(mock.effects[&effect][&AL_EAXREVERB_GAIN], 0.32);
        });
    }
}

mod initialize_openal_environment_reverb_effect {
    use super::*;

    #[test]
    fn starts_from_the_generic_room_under_its_own_kind() {
        let room = create_openal_environment_reverb_effect();
        let mut room = room.write().unwrap();
        room.decay_time = 9.0;
        initialize_openal_environment_reverb_effect(&mut room);
        assert_eq!(
            room.audio_effect_fields().kind,
            OPENAL_ENVIRONMENT_REVERB_EFFECT_KIND
        );
        assert_eq!(
            (
                room.decay_time,
                room.gain,
                room.reflections_delay,
                room.late_reverb_delay
            ),
            (1.49, 0.32, 0.007, 0.011)
        );
    }
}
