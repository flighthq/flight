//! flight-compiler: target-native

use std::collections::HashMap;

use super::*;

// A 1x2 bitmap whose rows differ, so a vertical flip is visible: red over blue.
fn two_row_bitmap() -> Ref<flight_bitmap::Bitmap> {
    let bitmap = flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 2, Some(0xff0000ff)));
    bitmap.write().unwrap().data[4..8].copy_from_slice(&[0, 0, 255, 255]);
    return bitmap;
}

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

mod resolve_custom_shader_effect_bitmap_input {
    use super::*;

    #[test]
    fn uses_the_source_directly_unless_the_sampler_requests_a_flip() {
        let effect = create_custom_shader_effect();
        let bitmap = two_row_bitmap();
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "other", true);
        let resolved =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &bitmap);
        assert!(Arc::ptr_eq(&resolved, &bitmap));
    }

    #[test]
    fn reverses_rows_and_reuses_one_copy_until_the_source_version_changes() {
        let effect = create_custom_shader_effect();
        let bitmap = two_row_bitmap();
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", true);
        let flipped =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &bitmap);
        assert!(!Arc::ptr_eq(&flipped, &bitmap));
        assert_eq!(
            flipped.read().unwrap().data[..],
            [0, 0, 255, 255, 255, 0, 0, 255]
        );
        assert_eq!(
            bitmap.read().unwrap().data[..],
            [255, 0, 0, 255, 0, 0, 255, 255]
        );

        bitmap.write().unwrap().data[4..8].copy_from_slice(&[0, 255, 0, 255]);
        let unchanged =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &bitmap);
        assert!(Arc::ptr_eq(&unchanged, &flipped));
        assert_eq!(
            flipped.read().unwrap().data[..],
            [0, 0, 255, 255, 255, 0, 0, 255]
        );

        bitmap.write().unwrap().version += 1;
        let refreshed =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &bitmap);
        assert!(Arc::ptr_eq(&refreshed, &flipped));
        assert_eq!(
            flipped.read().unwrap().data[..],
            [0, 255, 0, 255, 255, 0, 0, 255]
        );
    }

    #[test]
    fn mirrors_a_new_source_bound_to_the_same_sampler() {
        let effect = create_custom_shader_effect();
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", true);
        let first = two_row_bitmap();
        resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &first);
        let second = two_row_bitmap();
        second.write().unwrap().data[0..4].copy_from_slice(&[0, 255, 0, 255]);
        let flipped =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &second);
        assert_eq!(
            flipped.read().unwrap().data[..],
            [0, 0, 255, 255, 0, 255, 0, 255]
        );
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

mod set_custom_shader_effect_bitmap_input_flip_y {
    use super::*;

    #[test]
    fn selects_and_clears_the_flip_for_one_sampler_only() {
        let effect = create_custom_shader_effect();
        let bitmap = two_row_bitmap();
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", true);
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", true);
        assert_eq!(
            effect.read().unwrap().bitmap_input_orientations,
            Some(vec![("mask".to_string(), "flip-y".to_string())])
        );
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", false);
        let resolved =
            resolve_custom_shader_effect_bitmap_input(&effect.read().unwrap(), "mask", &bitmap);
        assert!(Arc::ptr_eq(&resolved, &bitmap));
        assert_eq!(
            effect.read().unwrap().bitmap_input_orientations,
            Some(vec![])
        );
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
