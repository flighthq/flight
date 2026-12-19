//! flight-compiler: target-native

use std::collections::HashMap;

use super::*;

mod create_custom_shader_effect {
    use super::*;

    #[test]
    fn carries_options() {
        let effect = create_custom_shader_effect();
        let mut uniforms = HashMap::new();
        uniforms.insert(
            "intensity".to_string(),
            CustomShaderUniformValue::Number(0.5),
        );
        let mut guard = effect.write().unwrap();
        guard.shader_key = "myEffect".to_string();
        guard.uniforms = Some(uniforms);
        drop(guard);
        assert_eq!(effect.read().unwrap().shader_key, "myEffect");
        assert_eq!(
            effect
                .read()
                .unwrap()
                .uniforms
                .as_ref()
                .unwrap()
                .get("intensity"),
            Some(&CustomShaderUniformValue::Number(0.5)),
        );
    }

    #[test]
    fn tags_the_intent_type() {
        assert_effect_kind(&create_custom_shader_effect(), "CustomShaderEffect");
    }
}

mod initialize_custom_shader_effect {
    use super::*;

    #[test]
    fn is_the_construction_initializer_of_create_custom_shader_effect() {
        let mut effect: CustomShaderEffect = flight_entity::allocate_entity();
        initialize_custom_shader_effect(&mut effect);
        assert_eq!(effect.effect_fields().kind, "CustomShaderEffect");
    }
}

mod set_custom_shader_effect_bitmap_input {
    use super::*;

    #[test]
    fn carries_named_bitmap_inputs() {
        let effect = create_custom_shader_effect();
        let first =
            flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 1, Some(0xff0000ff)));
        let replacement =
            flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 1, Some(0x00ff00ff)));
        let other =
            flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 1, Some(0x0000ffff)));

        set_custom_shader_effect_bitmap_input(&effect, "u_mask", &first);
        set_custom_shader_effect_bitmap_input(&effect, "u_other", &other);
        set_custom_shader_effect_bitmap_input(&effect, "u_mask", &replacement);

        let guard = effect.read().unwrap();
        let inputs = guard.bitmap_inputs.as_ref().unwrap();
        assert_eq!(inputs.len(), 2);
        assert_eq!(inputs[0].0, "u_mask");
        assert!(std::sync::Arc::ptr_eq(&inputs[0].1, &replacement));
        assert_eq!(inputs[1].0, "u_other");
        assert!(std::sync::Arc::ptr_eq(&inputs[1].1, &other));
    }
}

mod set_custom_shader_effect_blend {
    use super::*;
    #[test]
    fn preserves_the_preset_on_invalid_input_and_resets_to_default() {
        let effect = create_custom_shader_effect();
        for preset in [
            "replace",
            "premul",
            "add",
            "erase",
            "straight-alpha",
            "premultiplied-alpha",
            "normal",
            "multiply",
            "screen",
            "darken",
            "lighten",
            "subtract",
        ] {
            assert!(set_custom_shader_effect_blend(&effect, preset));
            assert!(!set_custom_shader_effect_blend(&effect, "other"));
            assert_eq!(effect.read().unwrap().blend_preset.as_deref(), Some(preset));
        }
        assert!(set_custom_shader_effect_blend(&effect, ""));
        assert!(effect.read().unwrap().blend_preset.is_none());
    }
}

mod set_custom_shader_effect_chain_input {
    use super::*;

    #[test]
    fn replaces_a_named_bitmap_or_source_without_duplicate_samplers() {
        let effect = create_custom_shader_effect();
        let bitmap = flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 1, None));
        set_custom_shader_effect_bitmap_input(&effect, "mask", &bitmap);
        set_custom_shader_effect_chain_input(&effect, "mask", "");
        set_custom_shader_effect_chain_input(&effect, "mask", "first");
        {
            let guard = effect.read().unwrap();
            assert!(guard.bitmap_inputs.as_ref().unwrap().is_empty());
            assert_eq!(
                guard.chain_inputs.as_deref().unwrap(),
                &[("mask".into(), "first".into())]
            );
        }
        set_custom_shader_effect_bitmap_input(&effect, "mask", &bitmap);
        assert!(
            effect
                .read()
                .unwrap()
                .chain_inputs
                .as_ref()
                .unwrap()
                .is_empty()
        );
    }
}

mod set_custom_shader_effect_input_sampling {
    use super::*;
    #[test]
    fn configures_independent_slots_atomically() {
        let effect = create_custom_shader_effect();
        assert!(set_custom_shader_effect_input_sampling(
            &effect,
            "",
            "linear",
            "clamp-to-edge"
        ));
        assert!(set_custom_shader_effect_input_sampling(
            &effect, "mask", "nearest", "repeat"
        ));
        assert!(!set_custom_shader_effect_input_sampling(
            &effect, "mask", "linear", "invalid"
        ));
        let effect = effect.read().unwrap();
        assert_eq!(effect.input_filters.as_ref().unwrap()[1].1, "nearest");
        assert_eq!(
            effect.input_address_modes.as_ref().unwrap()[0].1,
            "clamp-to-edge"
        );
    }
}

mod set_custom_shader_effect_uniform_number {
    use super::*;

    #[test]
    fn replaces_a_named_value() {
        let effect = create_custom_shader_effect();
        set_custom_shader_effect_uniform_number(&effect, "weight", 0.25);
        set_custom_shader_effect_uniform_number(&effect, "weight", 0.5);
        let guard = effect.read().unwrap();
        assert_eq!(
            guard.uniforms.as_ref().unwrap().get("weight"),
            Some(&CustomShaderUniformValue::Number(0.5)),
        );
    }
}

mod set_custom_shader_effect_uniform_numbers {
    use super::*;

    #[test]
    fn copies_a_named_list() {
        let effect = create_custom_shader_effect();
        let mut values = [0.25, 0.5];
        set_custom_shader_effect_uniform_numbers(&effect, "weights", &values);
        values.fill(0.0);
        let guard = effect.read().unwrap();
        assert_eq!(
            guard.uniforms.as_ref().unwrap().get("weights"),
            Some(&CustomShaderUniformValue::NumberList(vec![0.25, 0.5])),
        );
    }
}
