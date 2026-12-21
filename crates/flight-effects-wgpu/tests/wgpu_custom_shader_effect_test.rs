//! flight-compiler: target-native

use flight_bitmap::{create_bitmap, share_bitmap};
use std::sync::{Arc, Mutex};

use flight_bitmap::Bitmap;
use flight_effects::{
    CustomShaderEffect, create_custom_shader_effect, set_custom_shader_effect_bitmap_input,
    set_custom_shader_effect_bitmap_input_flip_y, set_custom_shader_effect_uniform_number,
    set_custom_shader_effect_uniform_numbers,
};
use flight_effects_wgpu::*;
use flight_entity::Ref;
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

const GAIN_EFFECT: &str = r#"
struct Uniforms {
    gain: f32,
}
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var scene_sampler: sampler;

@fragment
fn custom_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    return textureSample(scene, scene_sampler, uv) * uniforms.gain;
}
"#;

const TWO_INPUT_EFFECT: &str = r#"
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var scene_sampler: sampler;
@group(1) @binding(2) var mask: texture_2d<f32>;
@group(1) @binding(3) var mask_sampler: sampler;
@group(1) @binding(4) var plain: texture_2d<f32>;
@group(1) @binding(5) var plain_sampler: sampler;

@fragment
fn custom_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    return textureSample(scene, scene_sampler, uv)
        + textureSample(mask, mask_sampler, uv)
        + textureSample(plain, plain_sampler, uv);
}
"#;

const WIDE_EFFECT: &str = r#"
struct Uniforms {
    values: array<vec4f, 20>,
}
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var scene_sampler: sampler;

@fragment
fn custom_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    return textureSample(scene, scene_sampler, uv) * uniforms.values[19];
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

// Rows of every 1x2 texture upload, top row first as written.
fn recorded_two_row_uploads(records: &Arc<Mutex<Vec<WgpuCommandRecord>>>) -> Vec<[[u8; 4]; 2]> {
    return records
        .lock()
        .unwrap()
        .iter()
        .filter_map(|record| match record {
            WgpuCommandRecord::WriteTexture(write) if write.size[0] == 1 && write.size[1] == 2 => {
                let stride = write.bytes_per_row.unwrap_or(4) as usize;
                let row =
                    |start: usize| -> [u8; 4] { write.data[start..start + 4].try_into().unwrap() };
                Some([row(0), row(stride)])
            }
            _ => None,
        })
        .collect();
}

// A 1x2 bitmap with distinct rows, so the uploaded row order shows whether it was flipped.
fn two_row_bitmap(top: [u8; 4], bottom: [u8; 4]) -> Ref<Bitmap> {
    let bitmap = share_bitmap(create_bitmap(1, 2, Some(0)));
    let mut data = bitmap.write().unwrap();
    data.data[0..4].copy_from_slice(&top);
    data.data[4..8].copy_from_slice(&bottom);
    drop(data);
    return bitmap;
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

    // Successive draws in one frame reuse the pipeline's single uniform bind group over the state's
    // uniform ring, each at its own dynamic offset holding its own values: no per-draw buffer or
    // uniform bind group.
    #[test]
    fn reuses_one_uniform_bind_group_at_a_distinct_ring_offset_per_draw() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(16);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "gain", 0, 1, 4);
        register_wgpu_custom_shader_source(&mut state, "gain", GAIN_EFFECT, &bindings).unwrap();
        let source = create_test_target(&state, 8, 8);
        let dest = create_test_target(&state, 8, 8);
        let mut pool = create_wgpu_render_target_pool();
        let runner = get_wgpu_effect_runner(&state, "CustomShaderEffect").unwrap();
        let records = record_test_commands(&state);
        let gains = [0.25, 0.5, 0.75];
        with_test_frame(&mut state, |state| {
            for gain in gains {
                let effect = create_custom_shader_effect();
                effect.write().unwrap().shader_key = "gain".to_string();
                set_custom_shader_effect_uniform_number(&effect, "gain", gain);
                runner(
                    &mut WgpuEffectContext {
                        state,
                        source: source.clone(),
                        dest: dest.clone(),
                        pool: &mut pool,
                        scene_depth_texture: None,
                        scene_velocity_texture: None,
                    },
                    &*effect.read().unwrap(),
                );
            }
        });
        let uniform_sets: Vec<_> = recorded_set_bind_groups(&records)
            .into_iter()
            .filter(|set| set.index == 0)
            .collect();
        assert_eq!(uniform_sets.len(), gains.len());
        assert!(
            uniform_sets
                .iter()
                .all(|set| set.bind_group == uniform_sets[0].bind_group)
        );
        let offsets: Vec<u32> = uniform_sets.iter().map(|set| set.offsets[0]).collect();
        assert_eq!(offsets, [0, 256, 512]);
        let writes: Vec<_> = records
            .lock()
            .unwrap()
            .iter()
            .filter_map(|record| match record {
                WgpuCommandRecord::WriteBuffer(write) if write.data.len() == 16 => {
                    Some(write.clone())
                }
                _ => None,
            })
            .collect();
        assert_eq!(writes.len(), gains.len());
        for (write, (offset, gain)) in writes.iter().zip(offsets.iter().zip(gains)) {
            assert_eq!(write.buffer, writes[0].buffer);
            assert_eq!(write.offset, u64::from(*offset));
            assert_eq!(write.data[..4], gain.to_le_bytes());
        }
    }
    // A uniform struct wider than one 256-byte ring slot takes whole consecutive slots, so the
    // next draw's span starts past it rather than overlapping its tail.
    #[test]
    fn spans_whole_ring_slots_for_a_uniform_struct_wider_than_one_slot() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(320);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "values", 0, 80, 4);
        register_wgpu_custom_shader_source(&mut state, "wide", WIDE_EFFECT, &bindings).unwrap();
        let effect = create_custom_shader_effect();
        effect.write().unwrap().shader_key = "wide".to_string();
        set_custom_shader_effect_uniform_numbers(&effect, "values", &[1.0; 80]);
        let records = record_test_commands(&state);
        draw(&mut state, &effect.read().unwrap());
        draw(&mut state, &effect.read().unwrap());
        let offsets: Vec<u32> = recorded_set_bind_groups(&records)
            .into_iter()
            .filter(|set| set.index == 0)
            .map(|set| set.offsets[0])
            .collect();
        assert_eq!(offsets, [0, 512]);
    }

    #[test]
    fn uploads_a_flip_y_sampler_bottom_row_first_and_leaves_other_samplers_top_row_first() {
        let mut state = create_wgpu_render_state_for_test(None);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(0);
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "mask");
        set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, "plain");
        register_wgpu_custom_shader_source(&mut state, "rows", TWO_INPUT_EFFECT, &bindings)
            .unwrap();
        let effect = create_custom_shader_effect();
        effect.write().unwrap().shader_key = "rows".to_string();
        // Red over blue for the flipped sampler, green over yellow for the plain one.
        let mask = two_row_bitmap([255, 0, 0, 255], [0, 0, 255, 255]);
        let plain = two_row_bitmap([0, 255, 0, 255], [255, 255, 0, 255]);
        set_custom_shader_effect_bitmap_input(&effect, "mask", &mask);
        set_custom_shader_effect_bitmap_input(&effect, "plain", &plain);
        set_custom_shader_effect_bitmap_input_flip_y(&effect, "mask", true);
        let records = record_test_commands(&state);

        draw(&mut state, &effect.read().unwrap());

        let uploads = recorded_two_row_uploads(&records);
        assert!(
            uploads.contains(&[[0, 0, 255, 255], [255, 0, 0, 255]]),
            "{uploads:?}"
        );
        assert!(
            uploads.contains(&[[0, 255, 0, 255], [255, 255, 0, 255]]),
            "{uploads:?}"
        );
        assert!(
            !uploads.contains(&[[255, 0, 0, 255], [0, 0, 255, 255]]),
            "{uploads:?}"
        );
        assert_eq!(recorded_draws(&records).len(), 1);
        assert_eq!(
            mask.read().unwrap().data[..],
            [255, 0, 0, 255, 0, 0, 255, 255]
        );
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
