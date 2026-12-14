//! flight-compiler: target-native

use flight_bitmap::{create_bitmap, share_bitmap};
use flight_effects::{
    CustomShaderEffect, create_custom_shader_effect, set_custom_shader_effect_bitmap_input,
    set_custom_shader_effect_uniform_number, set_custom_shader_effect_uniform_numbers,
};
use flight_effects_wgpu::*;
use flight_render_wgpu::*;

use crate::support::*;

const EFFECT: &str = r#"
struct Uniforms {
    gain: f32,
    weights: vec2f,
}
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var scene_sampler: sampler;
@group(1) @binding(2) var mask: texture_2d<f32>;
@group(1) @binding(3) var mask_sampler: sampler;

@fragment
fn custom_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    let color = textureSample(scene, scene_sampler, uv);
    let mask_color = textureSample(mask, mask_sampler, uv);
    return color * uniforms.gain + mask_color * uniforms.weights.x;
}
"#;

fn draw(state: &mut WgpuRenderState, effect: &CustomShaderEffect) {
    let source = create_test_target(state, 8, 8);
    let dest = create_test_target(state, 8, 8);
    let mut pool = create_wgpu_render_target_pool();
    let runner = get_wgpu_effect_runner(state, "CustomShaderEffect").unwrap();
    with_test_frame(state, |state| {
        runner(
            &mut WgpuEffectContext {
                state,
                source,
                dest,
                pool: &mut pool,
                scene_depth_texture: None,
                scene_velocity_texture: None,
            },
            effect,
        );
    });
}

mod create_wgpu_custom_shader_effect_bindings {
    use super::*;

    #[test]
    fn records_the_uniform_struct_size() {
        let bindings = create_wgpu_custom_shader_effect_bindings(16);
        assert_eq!(bindings.uniform_byte_size, 16);
        assert!(bindings.bitmap_inputs.is_empty());
        assert!(bindings.uniforms.is_empty());
    }
}

mod register_wgpu_custom_shader_effect {
    use super::*;

    #[test]
    fn a_missing_shader_draws_one_passthrough_pass() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_shader_effect(&mut state);
        let effect = create_custom_shader_effect();
        let effect = effect.read().unwrap();
        assert!(!is_wgpu_effect_resolvable(&mut state, &*effect));
        let records = record_test_commands(&state);
        draw(&mut state, &effect);
        assert_eq!(recorded_draws(&records).len(), 1);
    }
}

mod register_wgpu_custom_shader_source {
    use super::*;

    #[test]
    fn draws_named_bitmap_and_numeric_inputs_after_rejecting_a_bad_replacement() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut other = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_shader_effect(&mut state);
        register_wgpu_custom_shader_effect(&mut other);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(16);
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "mask");
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "gain", 0, 1, 4);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "weights", 8, 2, 4);
        register_wgpu_custom_shader_source(&mut state, "shader", EFFECT, &bindings).unwrap();
        assert!(
            register_wgpu_custom_shader_source(&mut state, "shader", "broken", &bindings).is_err()
        );

        let effect = create_custom_shader_effect();
        effect.write().unwrap().shader_key = "shader".to_string();
        assert!(!is_wgpu_effect_resolvable(
            &mut state,
            &*effect.read().unwrap()
        ));
        set_custom_shader_effect_bitmap_input(
            &effect,
            "mask",
            &share_bitmap(create_bitmap(1, 1, Some(0xff00ffff))),
        );
        set_custom_shader_effect_uniform_number(&effect, "gain", 0.5);
        set_custom_shader_effect_uniform_numbers(&effect, "weights", &[0.25, 0.75]);
        let effect = effect.read().unwrap();
        assert!(is_wgpu_effect_resolvable(&mut state, &*effect));
        assert!(!is_wgpu_effect_resolvable(&mut other, &*effect));
        let records = record_test_commands(&state);
        draw(&mut state, &effect);
        assert!(
            recorded_bind_groups(&records)
                .iter()
                .any(|group| group.views.len() == 2)
        );
        assert!(records.lock().unwrap().iter().any(|record| {
            matches!(record, WgpuCommandRecord::WriteBuffer(write) if write.data == [0.5f32, 0.0, 0.25, 0.75].into_iter().flat_map(f32::to_le_bytes).collect::<Vec<_>>())
        }));
        assert_eq!(recorded_draws(&records).len(), 1);
    }
}

mod set_wgpu_custom_shader_effect_bitmap_binding {
    use super::*;

    #[test]
    fn preserves_binding_order_for_duplicate_names() {
        let mut bindings = create_wgpu_custom_shader_effect_bindings(0);
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "mask");
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "overlay");
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "mask");
        assert_eq!(bindings.bitmap_inputs, ["mask", "overlay"]);
    }
}

mod set_wgpu_custom_shader_effect_uniform_binding {
    use super::*;

    #[test]
    fn rejects_overlapping_bindings_when_registering() {
        let mut state = create_wgpu_render_state_for_test(None);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(16);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "gain", 0, 2, 4);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "weights", 4, 2, 4);
        let error = register_wgpu_custom_shader_source(&mut state, "shader", EFFECT, &bindings)
            .expect_err("overlapping uniforms are invalid");
        assert!(error.contains("overlapping"));
    }
}
