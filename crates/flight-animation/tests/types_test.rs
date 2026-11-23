//! flight-compiler: rust-only

use flight_animation::contract::*;

mod animation_interpolation_cubic {
    use super::*;

    #[test]
    fn returns_the_native_value_of_the_constant() {
        assert_eq!(
            animation_interpolation_cubic(),
            ANIMATION_INTERPOLATION_CUBIC as u8
        );
        assert_eq!(
            animation_interpolation_cubic(),
            AnimationInterpolation::Cubic as u8
        );
    }
}

mod animation_interpolation_linear {
    use super::*;

    #[test]
    fn returns_the_native_value_of_the_constant() {
        assert_eq!(
            animation_interpolation_linear(),
            ANIMATION_INTERPOLATION_LINEAR as u8
        );
        assert_eq!(
            animation_interpolation_linear(),
            AnimationInterpolation::Linear as u8
        );
    }
}

mod animation_interpolation_step {
    use super::*;

    #[test]
    fn returns_the_native_value_of_the_constant() {
        assert_eq!(
            animation_interpolation_step(),
            ANIMATION_INTERPOLATION_STEP as u8
        );
        assert_eq!(
            animation_interpolation_step(),
            AnimationInterpolation::Step as u8
        );
    }
}

mod animation_loop_mode_ping_pong {
    use super::*;

    #[test]
    fn returns_the_native_value_of_the_constant() {
        assert_eq!(
            animation_loop_mode_ping_pong(),
            ANIMATION_LOOP_MODE_PING_PONG as u8
        );
        assert_eq!(
            animation_loop_mode_ping_pong(),
            AnimationLoopMode::PingPong as u8
        );
    }
}

mod animation_loop_mode_repeat {
    use super::*;

    #[test]
    fn returns_the_native_value_of_the_constant() {
        assert_eq!(
            animation_loop_mode_repeat(),
            ANIMATION_LOOP_MODE_REPEAT as u8
        );
        assert_eq!(
            animation_loop_mode_repeat(),
            AnimationLoopMode::Repeat as u8
        );
    }
}

mod create_state_ref_from_index {
    use super::*;

    #[test]
    fn wraps_usize_in_state_ref_index() {
        let state = create_state_ref_from_index(3);
        match state {
            StateRef::Index(i) => assert_eq!(i, 3),
            _ => panic!("expected StateRef::Index"),
        }
    }
}

mod create_state_ref_from_name {
    use super::*;

    #[test]
    fn wraps_str_in_state_ref_name() {
        let state = create_state_ref_from_name("idle");
        match state {
            StateRef::Name(n) => assert_eq!(n, "idle"),
            _ => panic!("expected StateRef::Name"),
        }
    }
}

mod linear_easing_identity {
    use super::*;

    #[test]
    fn returns_input_unchanged() {
        assert_eq!(linear_easing_identity(0.0), 0.0);
        assert_eq!(linear_easing_identity(0.5), 0.5);
        assert_eq!(linear_easing_identity(1.0), 1.0);
    }
}
