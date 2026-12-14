use super::*;

mod create_audio_delay_effect {
    use super::*;

    #[test]
    fn describes_a_quarter_second_echo_at_half_mix() {
        let effect = create_audio_delay_effect();
        let effect = effect.read().unwrap();
        assert_eq!(effect.audio_effect_fields().kind, AUDIO_DELAY_EFFECT_KIND);
        assert_eq!(
            (effect.delay_time, effect.feedback, effect.mix),
            (0.25, 0.3, 0.5)
        );
    }
}

mod create_audio_filter_effect {
    use super::*;

    #[test]
    fn describes_a_flat_low_pass_at_one_kilohertz() {
        let effect = create_audio_filter_effect();
        let effect = effect.read().unwrap();
        assert_eq!(effect.audio_effect_fields().kind, AUDIO_FILTER_EFFECT_KIND);
        assert_eq!(effect.filter_type, AudioFilterType::LowPass);
        assert_eq!(
            (effect.frequency, effect.gain, effect.q),
            (1_000.0, 0.0, std::f32::consts::FRAC_1_SQRT_2)
        );
    }
}

mod initialize_audio_delay_effect {
    use super::*;

    #[test]
    fn restores_the_defaults() {
        let effect = create_audio_delay_effect();
        let mut effect = effect.write().unwrap();
        effect.mix = 1.0;
        initialize_audio_delay_effect(&mut effect);
        assert_eq!(effect.mix, 0.5);
    }
}

mod initialize_audio_effect {
    use super::*;

    #[test]
    fn sets_the_kind() {
        let effect = create_audio_delay_effect();
        let mut effect = effect.write().unwrap();
        initialize_audio_effect(&mut *effect, "acme:chorus");
        assert_eq!(effect.audio_effect_fields().kind, "acme:chorus");
    }
}

mod initialize_audio_filter_effect {
    use super::*;

    #[test]
    fn restores_the_defaults() {
        let effect = create_audio_filter_effect();
        let mut effect = effect.write().unwrap();
        effect.filter_type = AudioFilterType::Notch;
        initialize_audio_filter_effect(&mut effect);
        assert_eq!(effect.filter_type, AudioFilterType::LowPass);
    }
}
