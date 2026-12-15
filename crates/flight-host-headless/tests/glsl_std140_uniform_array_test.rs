//! flight-compiler: target-native

//! A translated GLSL shader reading std140-padded uniform arrays on a real adapter. The host lays
//! the uniform block out as std140 (every array element on a 16-byte stride); the shader must read
//! each element of each array at its own index, which only a real device executing the translated
//! WGSL can show.

use flight_glsl_to_wgsl::{GlslShaderStage, translate_glsl_to_wgsl};
use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const COMPUTE: &str = r#"#version 450
layout(local_size_x = 1) in;
layout(set = 0, binding = 0) uniform Params { vec2 offsets[4]; float gains[3]; float tail; } params;
layout(set = 0, binding = 1) buffer Out { float values[12]; } result;
void main() {
    for (int i = 0; i < 4; i++) {
        result.values[2 * i] = params.offsets[i].x;
        result.values[2 * i + 1] = params.offsets[i].y;
    }
    for (int i = 0; i < 3; i++) {
        result.values[8 + i] = params.gains[i];
    }
    result.values[11] = params.tail;
}
"#;

// The std140 block: offsets[i] at 16 * i, gains[i] at 64 + 16 * i, tail at 112. Padding words hold
// a sentinel so a shader that reads with the wrong stride picks it up.
fn create_std140_params() -> Vec<f32> {
    let mut words = vec![-99.0f32; 32];
    for i in 0..4 {
        words[4 * i] = 10.0 + i as f32;
        words[4 * i + 1] = 20.0 + i as f32;
    }
    for i in 0..3 {
        words[16 + 4 * i] = 30.0 + i as f32;
    }
    words[28] = 40.0;
    return words;
}

mod translate_glsl_to_wgsl {
    use super::*;

    #[test]
    fn reads_every_index_of_std140_padded_uniform_arrays_on_a_device() {
        let test = "reads_every_index_of_std140_padded_uniform_arrays_on_a_device";
        let Some(host) = create_test_headless_host(test) else {
            return;
        };
        let state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
        let native = get_wgpu_render_state_native_device(&state);
        let device = &native.device;
        let wgsl = translate_glsl_to_wgsl(COMPUTE, GlslShaderStage::Compute).unwrap();
        let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: None,
            source: wgpu::ShaderSource::Wgsl(wgsl.as_str().into()),
        });
        let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
            label: None,
            layout: None,
            module: &module,
            entry_point: Some("main"),
            compilation_options: Default::default(),
            cache: None,
        });
        let params: Vec<u8> = create_std140_params()
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect();
        let uniform = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: params.len() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        native.queue.write_buffer(&uniform, 0, &params);
        let output = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 48,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let read = device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 48,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: output.as_entire_binding(),
                },
            ],
        });
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        {
            let mut pass = encoder.begin_compute_pass(&wgpu::ComputePassDescriptor::default());
            pass.set_pipeline(&pipeline);
            pass.set_bind_group(0, &bind_group, &[]);
            pass.dispatch_workgroups(1, 1, 1);
        }
        encoder.copy_buffer_to_buffer(&output, 0, &read, 0, 48);
        native.queue.submit([encoder.finish()]);
        let error = pollster::block_on(scope.pop());
        assert!(error.is_none(), "{error:?}\n{wgsl}");
        read.slice(..).map_async(wgpu::MapMode::Read, |result| {
            result.expect("the read-back buffer maps");
        });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the device settles");
        let bytes = read
            .slice(..)
            .get_mapped_range()
            .expect("the mapped range")
            .to_vec();
        let values: Vec<f32> = bytes
            .chunks(4)
            .map(|word| f32::from_le_bytes(word.try_into().unwrap()))
            .collect();
        assert_eq!(
            values,
            [
                10.0, 20.0, 11.0, 21.0, 12.0, 22.0, 13.0, 23.0, 30.0, 31.0, 32.0, 40.0
            ]
        );
    }
}
