//! flight-compiler: rust-only — native preset getters.

mod spring_preset_bouncy {
    use flight_spring::{SPRING_PRESET_BOUNCY, spring_preset_bouncy};

    #[test]
    fn returns_the_bouncy_preset() {
        let preset = spring_preset_bouncy();
        assert_eq!(preset, SPRING_PRESET_BOUNCY);
        assert_eq!(preset.damping_ratio, 0.35);
        assert_eq!(preset.frequency, 2.0);
    }
}

mod spring_preset_gentle {
    use flight_spring::{SPRING_PRESET_GENTLE, spring_preset_gentle};

    #[test]
    fn returns_the_gentle_preset() {
        let preset = spring_preset_gentle();
        assert_eq!(preset, SPRING_PRESET_GENTLE);
        assert_eq!(preset.damping_ratio, 0.8);
        assert_eq!(preset.frequency, 1.5);
    }
}

mod spring_preset_stiff {
    use flight_spring::{SPRING_PRESET_STIFF, spring_preset_stiff};

    #[test]
    fn returns_the_stiff_preset() {
        let preset = spring_preset_stiff();
        assert_eq!(preset, SPRING_PRESET_STIFF);
        assert_eq!(preset.damping_ratio, 1.0);
        assert_eq!(preset.frequency, 4.0);
    }
}
