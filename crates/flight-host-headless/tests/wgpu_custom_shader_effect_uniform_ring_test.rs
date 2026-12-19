//! flight-compiler: target-native

//! Successive custom shader effect draws in one frame, each with its own uniform values, read back
//! on a real adapter. Queue writes land before any of the frame's passes run, so the draws only
//! keep their own values when each reads a distinct span of the effect uniform ring; the noop
//! device the effects-wgpu tests use records the offsets but draws nothing.

use std::sync::{Arc, RwLock};

use flight_effects::{create_custom_shader_effect, set_custom_shader_effect_uniform_number};
use flight_effects_wgpu::*;
use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 4;
const LEVEL_EFFECT: &str = r#"
struct Uniforms {
    level: f32,
}
@group(0) @binding(0) var<uniform> uniforms: Uniforms;
@group(1) @binding(0) var scene: texture_2d<f32>;
@group(1) @binding(1) var scene_sampler: sampler;

@fragment
fn custom_fragment(@location(0) uv: vec2f) -> @location(0) vec4f {
    return vec4f(uniforms.level, 1.0 - uniforms.level, 0.0, 1.0);
}
"#;

fn read_back_first_pixel(native: &WgpuNativeDevice, texture: &wgpu::Texture) -> [u8; 4] {
    let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: 256 * u64::from(SIZE),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(256),
                rows_per_image: None,
            },
        },
        wgpu::Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
    );
    native.queue.submit([encoder.finish()]);
    buffer.slice(..).map_async(wgpu::MapMode::Read, |result| {
        result.expect("the read-back buffer maps");
    });
    native
        .device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the device settles");
    let bytes = buffer
        .slice(..)
        .get_mapped_range()
        .expect("the mapped range")
        .to_vec();
    return bytes[..4].try_into().unwrap();
}

mod register_wgpu_custom_shader_source {
    use super::*;

    #[test]
    fn bitmap_flip_y_is_per_sampler_and_refreshes_on_invalidation() {
        let Some(host) = create_test_headless_host("bitmap_flip_y") else {
            return;
        };
        let mut state =
            create_known_scene_render_state(get_headless_host_wgpu_device(&host).unwrap());
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(0);
        for key in ["plain", "flipped"] {
            set_wgpu_custom_shader_effect_bitmap_binding(&mut bindings, key);
        }
        register_wgpu_custom_shader_source(
            &mut state,
            "rows",
            r#"
            @group(1) @binding(2) var plain: texture_2d<f32>;
            @group(1) @binding(4) var flipped: texture_2d<f32>;
            @fragment fn main(@location(0) uv: vec2f) -> @location(0) vec4f {
                return vec4f(textureLoad(plain,vec2i(0),0).r,textureLoad(flipped,vec2i(0),0).gb,1.);
            }
        "#,
            &bindings,
        )
        .unwrap();
        let effect = create_custom_shader_effect();
        effect.write().unwrap().shader_key = "rows".into();
        let bitmap =
            flight_bitmap::share_bitmap(flight_bitmap::create_bitmap(1, 2, Some(0xff0000ff)));
        for key in ["plain", "flipped"] {
            flight_effects::set_custom_shader_effect_bitmap_input(&effect, key, &bitmap);
        }
        flight_effects::set_custom_shader_effect_bitmap_input_flip_y(&effect, "flipped", true);
        let operations = [WgpuEffectOperation::Effect(effect)];
        let screen = create_headless_host_render_target(&host, SIZE, SIZE).unwrap();
        let target = create_wgpu_texture_render_target(
            &state,
            4.,
            4.,
            Some(wgpu::TextureFormat::Rgba8Unorm),
            None,
            None,
        );
        let mut pipeline = create_wgpu_effect_state(&state, None);
        for (color, expected) in [
            (0x0000ffff, [255, 0, 255, 255]),
            (0x00ff00ff, [255, 255, 0, 255]),
        ] {
            flight_bitmap::set_bitmap_pixel(&mut bitmap.write().unwrap(), 0, 1, color);
            begin_wgpu_frame(&mut state);
            let mut parent = begin_wgpu_render_pass(&mut state, &screen, None);
            let pass = begin_wgpu_effect_pass(&mut parent, &mut pipeline, None, None);
            end_wgpu_effect_pass_to_target(pass, &mut pipeline, &operations, Some(&target));
            end_wgpu_render_pass(parent);
            submit_wgpu_frame(&mut state);
            assert_eq!(read_back_first_pixel(&native, &target.texture), expected);
        }
    }

    #[test]
    fn present_to_caller_texture_and_resume_parent() {
        let Some(host) = create_test_headless_host("present_to_caller_texture") else {
            return;
        };
        let mut state =
            create_known_scene_render_state(get_headless_host_wgpu_device(&host).unwrap());
        let native = get_wgpu_render_state_native_device(&state);
        let screen = create_headless_host_render_target(&host, 8, 8).unwrap();
        let target = create_wgpu_texture_render_target(
            &state,
            4.,
            4.,
            Some(wgpu::TextureFormat::Rgba8Unorm),
            None,
            None,
        );
        let mut pipeline = create_wgpu_effect_state(&state, None);
        begin_wgpu_frame(&mut state);
        let mut parent = begin_wgpu_render_pass(&mut state, &screen, None);
        let clear = flight_render::RenderTargetClear {
            color: Some([0., 1., 0., 1.]),
            colors: None,
            depth: None,
            stencil: None,
        };
        let pass = begin_wgpu_effect_pass(&mut parent, &mut pipeline, Some(&clear), None);
        end_wgpu_effect_pass_to_target(pass, &mut pipeline, &[], Some(&target));
        end_wgpu_render_pass(parent);
        submit_wgpu_frame(&mut state);
        assert_eq!(
            read_back_first_pixel(&native, &target.texture),
            [0, 255, 0, 255]
        );
    }

    #[test]
    fn original_and_named_step_survive_ping_pong_reuse() {
        use flight_effects::{
            EffectRef, set_custom_shader_effect_chain_input, set_effect_step_name,
        };
        let Some(host) =
            create_test_headless_host("original_and_named_step_survive_ping_pong_reuse")
        else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(16);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "level", 0, 1, 4);
        register_wgpu_custom_shader_source(&mut state, "level", LEVEL_EFFECT, &bindings).unwrap();
        let mut mix = create_wgpu_custom_shader_effect_bindings(0);
        for name in ["original", "early"] {
            set_wgpu_custom_shader_effect_bitmap_binding(&mut mix, name);
        }
        register_wgpu_custom_shader_source(&mut state,"mix",r#"
            @group(1) @binding(0) var current: texture_2d<f32>;
            @group(1) @binding(2) var original: texture_2d<f32>;
            @group(1) @binding(4) var early: texture_2d<f32>;
            @fragment fn main(@location(0) uv: vec2f) -> @location(0) vec4f {
                let p=vec2i(0);
                return vec4f(textureLoad(current,p,0).r,textureLoad(early,p,0).r,1.-textureLoad(original,p,0).a,1.);
            }
        "#,&mix).unwrap();
        let mut pool = create_wgpu_render_texture_pool();
        let mut descriptor = flight_render::contract::create_render_target_descriptor();
        descriptor.width = 4.;
        descriptor.height = 4.;
        let source = acquire_wgpu_render_texture(&state, &mut pool, &descriptor);
        let dest = acquire_wgpu_render_texture(&state, &mut pool, &descriptor);
        let scratch = acquire_wgpu_render_texture(&state, &mut pool, &descriptor);
        let mut effects: Vec<EffectRef> = Vec::new();
        for level in [0.2, 0.5, 0.8] {
            let effect = create_custom_shader_effect();
            effect.write().unwrap().shader_key = "level".into();
            set_custom_shader_effect_uniform_number(&effect, "level", level);
            effects.push(effect);
        }
        set_effect_step_name(&effects[0], "first");
        let last = create_custom_shader_effect();
        last.write().unwrap().shader_key = "mix".into();
        set_custom_shader_effect_chain_input(&last, "original", "");
        set_custom_shader_effect_chain_input(&last, "early", "first");
        effects.push(last);
        begin_wgpu_frame(&mut state);
        write_wgpu_render_texture_target(
            &mut state,
            &mut source.write().unwrap(),
            |state, target| {
                flight_effects_wgpu::contract::clear_wgpu_effect_target(
                    state,
                    &target.read().unwrap(),
                );
            },
        );
        assert!(apply_wgpu_effects_to_render_texture(
            &mut state,
            &mut pool,
            &source.read().unwrap(),
            &mut dest.write().unwrap(),
            &mut scratch.write().unwrap(),
            &effects
        ));
        submit_wgpu_frame(&mut state);
        let result = get_wgpu_render_texture_target(&mut state, &dest.read().unwrap()).unwrap();
        let pixel = read_back_first_pixel(&native, &result.read().unwrap().texture);
        assert_eq!(pixel, [204, 51, 255, 255]);

        // Run the same chain through the scene driver with a caller-owned destination.
        let screen = create_headless_host_render_target(&host, SIZE, SIZE).unwrap();
        let mut pipeline = create_wgpu_effect_state(&state, None);
        let operations: Vec<_> = effects
            .into_iter()
            .map(WgpuEffectOperation::Effect)
            .collect();
        let clear = flight_render::RenderTargetClear {
            color: Some([0.; 4]),
            ..Default::default()
        };
        begin_wgpu_frame(&mut state);
        let mut parent = begin_wgpu_render_pass(&mut state, &screen, None);
        let pass = begin_wgpu_effect_pass(&mut parent, &mut pipeline, Some(&clear), None);
        end_wgpu_effect_pass_to_target(
            pass,
            &mut pipeline,
            &operations,
            Some(&result.read().unwrap()),
        );
        end_wgpu_render_pass(parent);
        submit_wgpu_frame(&mut state);
        assert_eq!(
            read_back_first_pixel(&native, &result.read().unwrap().texture),
            pixel
        );
    }

    #[test]
    fn repeated_mask_erases_opaque_pixels_and_switches_back_to_replace() {
        use flight_effects::{
            set_custom_shader_effect_blend, set_custom_shader_effect_input_sampling,
        };
        let Some(host) = create_test_headless_host("repeated_mask_erases_opaque_pixels") else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        let bindings = create_wgpu_custom_shader_effect_bindings(0);
        register_wgpu_custom_shader_source(
            &mut state,
            "mask",
            r#"
            @fragment fn mask(@location(0) uv:vec2f)->@location(0) vec4f{
                return vec4f(select(0.,1.,abs(uv.x-0.5)<0.26));
            }"#,
            &bindings,
        )
        .unwrap();
        register_wgpu_custom_shader_source(
            &mut state,
            "sample",
            r#"
            @group(1) @binding(0) var scene:texture_2d<f32>;
            @group(1) @binding(1) var s:sampler;
            @fragment fn sample_mask(@location(0) uv:vec2f)->@location(0) vec4f{
                return textureSample(scene,s,vec2f(1.5,0.5));
            }"#,
            &bindings,
        )
        .unwrap();
        let target = |state: &WgpuRenderState| {
            Arc::new(RwLock::new(create_wgpu_texture_render_target(
                state,
                4.,
                4.,
                Some(wgpu::TextureFormat::Rgba8Unorm),
                None,
                None,
            )))
        };
        let mask = target(&state);
        let output = target(&state);
        let effect = create_custom_shader_effect();
        let runner = get_wgpu_effect_runner(&state, "CustomShaderEffect").unwrap();
        let mut pool = create_wgpu_render_target_pool();
        let mut draw = |state: &mut WgpuRenderState, source: &_, dest: &_| {
            runner(
                &mut WgpuEffectContext {
                    state,
                    source: Arc::clone(source),
                    dest: Arc::clone(dest),
                    pool: &mut pool,
                    scene_depth_texture: None,
                    scene_velocity_texture: None,
                },
                &*effect.read().unwrap(),
            );
        };
        begin_wgpu_frame(&mut state);
        effect.write().unwrap().shader_key = "mask".into();
        draw(&mut state, &output, &mask);
        effect.write().unwrap().shader_key = "sample".into();
        assert!(set_custom_shader_effect_input_sampling(
            &effect, "", "nearest", "repeat"
        ));
        draw(&mut state, &mask, &output);
        submit_wgpu_frame(&mut state);
        assert_eq!(
            read_back_first_pixel(&native, &output.read().unwrap().texture),
            [255; 4]
        );
        for (preset, expected) in [("erase", 0), ("replace", 255)] {
            begin_wgpu_frame(&mut state);
            assert!(set_custom_shader_effect_blend(&effect, preset));
            draw(&mut state, &mask, &output);
            submit_wgpu_frame(&mut state);
            assert_eq!(
                read_back_first_pixel(&native, &output.read().unwrap().texture),
                [expected; 4]
            );
        }
    }

    #[test]
    fn fixed_function_presets_match_gl_and_restore_replace() {
        let Some(host) = create_test_headless_host("fixed_function_presets") else {
            return;
        };
        let mut state =
            create_known_scene_render_state(get_headless_host_wgpu_device(&host).unwrap());
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        let bindings = create_wgpu_custom_shader_effect_bindings(0);
        for (key, value) in [("backdrop", "0.5,0.,0.,1."), ("blend", "0.25,uv.x,0.,0.5")] {
            register_wgpu_custom_shader_source(&mut state,key,&format!("@fragment fn main(@location(0) uv: vec2f) -> @location(0) vec4f {{ return vec4f({value}); }}"),&bindings).unwrap();
        }
        let target = || {
            Arc::new(RwLock::new(create_wgpu_texture_render_target(
                &state,
                4.,
                4.,
                Some(wgpu::TextureFormat::Rgba8Unorm),
                None,
                None,
            )))
        };
        let source = target();
        let dest = target();
        let runner = get_wgpu_effect_runner(&state, "CustomShaderEffect").unwrap();
        let mut pool = create_wgpu_render_target_pool();
        let effect = create_custom_shader_effect();
        for (preset, red, alpha) in [
            ("replace", 64, 128),
            ("premul", 128, 255),
            ("add", 191, 255),
            ("erase", 64, 128),
            ("straight-alpha", 96, 255),
            ("premultiplied-alpha", 128, 255),
            ("normal", 128, 255),
            ("multiply", 96, 255),
            ("screen", 159, 255),
            ("darken", 64, 128),
            ("lighten", 128, 255),
            ("subtract", 64, 128),
            ("replace", 64, 128),
        ] {
            begin_wgpu_frame(&mut state);
            for (key, blend) in [("backdrop", "replace"), ("blend", preset)] {
                effect.write().unwrap().shader_key = key.into();
                assert!(flight_effects::set_custom_shader_effect_blend(
                    &effect, blend
                ));
                runner(
                    &mut WgpuEffectContext {
                        state: &mut state,
                        source: source.clone(),
                        dest: dest.clone(),
                        pool: &mut pool,
                        scene_depth_texture: None,
                        scene_velocity_texture: None,
                    },
                    &*effect.read().unwrap(),
                );
            }
            submit_wgpu_frame(&mut state);
            let pixel = read_back_first_pixel(&native, &dest.read().unwrap().texture);
            assert!(
                pixel[0].abs_diff(red) <= 1 && pixel[3].abs_diff(alpha) <= 1,
                "{preset}: {pixel:?}"
            );
        }
    }

    // Three draws in one frame write 0.2, 0.5 and 0.8 into their own targets. Sharing one uniform
    // span would leave every target at the last value, 0.8 (red 204).
    #[test]
    fn keeps_each_draws_own_uniforms_across_successive_draws_in_one_frame() {
        let test = "keeps_each_draws_own_uniforms_across_successive_draws_in_one_frame";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        let mut bindings = create_wgpu_custom_shader_effect_bindings(16);
        set_wgpu_custom_shader_effect_uniform_binding(&mut bindings, "level", 0, 1, 4);
        register_wgpu_custom_shader_source(&mut state, "level", LEVEL_EFFECT, &bindings).unwrap();
        let format = Some(wgpu::TextureFormat::Rgba8Unorm);
        let size = f64::from(SIZE);
        let target = |state: &WgpuRenderState| {
            return Arc::new(RwLock::new(create_wgpu_texture_render_target(
                state, size, size, format, None, None,
            )));
        };
        let source = target(&state);
        let levels: [f32; 3] = [0.2, 0.5, 0.8];
        let dests: Vec<_> = levels.iter().map(|_| target(&state)).collect();
        let mut pool = create_wgpu_render_target_pool();
        let runner = get_wgpu_effect_runner(&state, "CustomShaderEffect").unwrap();
        begin_wgpu_frame(&mut state);
        for (level, dest) in levels.iter().zip(&dests) {
            let effect = create_custom_shader_effect();
            effect.write().unwrap().shader_key = "level".to_string();
            set_custom_shader_effect_uniform_number(&effect, "level", *level);
            runner(
                &mut WgpuEffectContext {
                    state: &mut state,
                    source: source.clone(),
                    dest: dest.clone(),
                    pool: &mut pool,
                    scene_depth_texture: None,
                    scene_velocity_texture: None,
                },
                &*effect.read().unwrap(),
            );
        }
        submit_wgpu_frame(&mut state);
        let pixels: Vec<[u8; 4]> = dests
            .iter()
            .map(|dest| read_back_first_pixel(&native, &dest.read().unwrap().texture))
            .collect();
        let expected: Vec<[u8; 4]> = levels
            .iter()
            .map(|level| {
                let red = (level * 255.0).round() as u8;
                return [red, 255 - red, 0, 255];
            })
            .collect();
        for (pixel, want) in pixels.iter().zip(&expected) {
            assert!(
                pixel.iter().zip(want).all(|(a, e)| a.abs_diff(*e) <= 1),
                "pixels {pixels:?} != {expected:?}"
            );
        }
    }
}
