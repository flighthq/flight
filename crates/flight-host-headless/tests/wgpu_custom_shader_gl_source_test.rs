//! flight-compiler: target-native

//! The GLSL ES 3.00 effect source the GL runner compiles, registered on wgpu with its layout
//! reflected, drawn on a real adapter. The uniform values reach the shader only at the offsets the
//! reflection found, so a wrong offset or array stride changes the pixels. The source, uniforms and
//! expected pixels are the ones the strict C parity consumer (`custom_shader_gl_source_parity.c`)
//! checks on GL, so both backends answer to one oracle.

use std::sync::{Arc, RwLock};

use flight_effects::{
    create_custom_shader_effect, set_custom_shader_effect_bitmap_input,
    set_custom_shader_effect_uniform_number, set_custom_shader_effect_uniform_numbers,
};
use flight_effects_wgpu::*;
use flight_glsl_to_wgsl::{
    register_wgpu_custom_shader_gl_source, register_wgpu_custom_shader_glsl_source,
};
use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 8;

// A white mask times gain and tint, plus the offset and the fourth tap, plus a quarter of the
// horizontal texture coordinate in red. Every other tap is 0.9, so reading the array on the wrong
// stride lands on a different value.
const GL_SOURCE: &str = "#version 300 es
precision highp float;
in vec2 v_texCoord;
uniform sampler2D u_texture0;
uniform sampler2D u_mask;
uniform float u_gain;
uniform vec2 u_offset;
uniform vec4 u_tint;
uniform float u_taps[5];
out vec4 o_color;
void main() {
  vec3 mask = texture(u_mask, v_texCoord).rgb;
  vec3 lit = mask * u_gain * u_tint.rgb + vec3(u_offset, u_taps[3]);
  o_color = vec4(lit + vec3(0.25 * v_texCoord.x, 0.0, 0.0), 1.0);
}";

fn read_back(native: &WgpuNativeDevice, texture: &wgpu::Texture) -> Vec<u8> {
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
    let padded = buffer
        .slice(..)
        .get_mapped_range()
        .expect("the mapped range")
        .to_vec();
    return padded
        .chunks(256)
        .flat_map(|row| row[..4 * SIZE as usize].to_vec())
        .collect();
}

mod register_wgpu_custom_shader_gl_source {
    use super::*;

    #[test]
    fn draws_the_gl_runner_s_source_with_its_reflected_uniforms() {
        let test = "draws_the_gl_runner_s_source_with_its_reflected_uniforms";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let mut state =
            create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        register_wgpu_custom_shader_effect(&mut state);
        // The Vulkan-style GLSL path refuses the GL runner's dialect outright.
        let bindings = create_wgpu_custom_shader_effect_bindings(0);
        assert!(
            register_wgpu_custom_shader_glsl_source(&mut state, "gl", GL_SOURCE, &bindings)
                .is_err()
        );
        register_wgpu_custom_shader_gl_source(&mut state, "gl", GL_SOURCE).unwrap();
        assert!(register_wgpu_custom_shader_gl_source(&mut state, "gl", "broken").is_err());

        let effect = create_custom_shader_effect();
        effect.write().unwrap().shader_key = "gl".into();
        let mask = Arc::new(RwLock::new(flight_bitmap::create_bitmap(
            1,
            1,
            Some(0xffffffff),
        )));
        set_custom_shader_effect_bitmap_input(&effect, "u_mask", &mask);
        set_custom_shader_effect_uniform_number(&effect, "u_gain", 0.5);
        set_custom_shader_effect_uniform_numbers(&effect, "u_offset", &[0.1, 0.3]);
        set_custom_shader_effect_uniform_numbers(&effect, "u_tint", &[0.4, 0.2, 0.6, 1.0]);
        set_custom_shader_effect_uniform_numbers(&effect, "u_taps", &[0.9, 0.9, 0.9, 0.25, 0.9]);
        let target = |state: &WgpuRenderState| {
            return Arc::new(RwLock::new(create_wgpu_texture_render_target(
                state,
                f64::from(SIZE),
                f64::from(SIZE),
                Some(wgpu::TextureFormat::Rgba8Unorm),
                None,
                None,
            )));
        };
        let source = target(&state);
        let output = target(&state);
        let runner = get_wgpu_effect_runner(&state, "CustomShaderEffect").unwrap();
        let mut pool = create_wgpu_render_target_pool();
        begin_wgpu_frame(&mut state);
        runner(
            &mut WgpuEffectContext {
                state: &mut state,
                source: Arc::clone(&source),
                dest: Arc::clone(&output),
                pool: &mut pool,
                scene_depth_texture: None,
                scene_velocity_texture: None,
            },
            &*effect.read().unwrap(),
        );
        submit_wgpu_frame(&mut state);
        // (0.5 * 0.4 + 0.1 + 0.25 * (x + 0.5) / 8, 0.5 * 0.2 + 0.3, 0.5 * 0.6 + 0.25, 1) on every row.
        let pixels = read_back(&native, &output.read().unwrap().texture);
        for (index, pixel) in pixels.chunks(4).enumerate() {
            let x = (index % SIZE as usize) as f64;
            let expected = [
                (0.3 + 0.25 * (x + 0.5) / f64::from(SIZE)) * 255.0,
                0.4 * 255.0,
                0.55 * 255.0,
                255.0,
            ];
            for (channel, expected) in pixel.iter().zip(expected) {
                assert!(
                    (f64::from(*channel) - expected).abs() <= 2.5,
                    "pixel {index} is {pixel:?}, expected near {expected:?}"
                );
            }
        }
    }
}
