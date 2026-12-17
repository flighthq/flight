//! flight-compiler: target-native

use super::*;

#[derive(Default)]
struct TestEffect {
    fields: EffectFields,
}

flight_effects::impl_effect!(TestEffect);

mod initialize_effect {
    use super::*;

    #[test]
    fn is_the_construction_initializer_used_by_effect_factories() {
        let mut effect: TestEffect = flight_entity::allocate_entity();
        initialize_effect(&mut effect, "acme.TestEffect");
        assert_eq!(effect.effect_fields().kind, "acme.TestEffect");
    }
}

mod set_effect_step_name {
    use super::*;
    #[test]
    fn names_and_unsets_an_arbitrary_step() {
        let effect: EffectRef = create_blur_effect();
        set_effect_step_name(&effect, "first");
        assert_eq!(
            effect.read().unwrap().effect_fields().step_name.as_deref(),
            Some("first")
        );
        set_effect_step_name(&effect, "");
        assert!(effect.read().unwrap().effect_fields().step_name.is_none());
    }
}
