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
