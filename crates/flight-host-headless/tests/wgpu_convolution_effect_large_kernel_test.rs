//! flight-compiler: target-native

//! The large-kernel WGPU convolution runner measured on a real adapter against the CPU bitmap
//! convolution. Several 15x15 passes are encoded into one frame before its single submit; each pass
//! must use its own weights, which a shared weight buffer would not survive (every queue write lands
//! before the submit, so the GPU would run all passes with the last pass's kernel).

use std::sync::{Arc, RwLock};

use flight_bitmap::{
    BitmapConvolutionOptions, BitmapEdgeMode, convolve_bitmap, create_bitmap, create_bitmap_region,
};
use flight_effects::create_convolution_effect;
use flight_effects_wgpu::contract::apply_convolution_effect_large_kernel_to_wgpu;
use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 32;
const KERNEL: usize = 15;

// An opaque image whose every pixel differs from its neighbours, so a kernel read at the wrong
// index, or another pass's kernel, moves the result.
fn get_source_pixels() -> Vec<u8> {
    let mut pixels = vec![0_u8; (SIZE * SIZE * 4) as usize];
    for y in 0..SIZE {
        for x in 0..SIZE {
            let index = ((y * SIZE + x) * 4) as usize;
            pixels[index] = (x * 8) as u8;
            pixels[index + 1] = (y * 8) as u8;
            pixels[index + 2] = ((x ^ y) * 8) as u8;
            pixels[index + 3] = 255;
        }
    }
    return pixels;
}

// A kernel with a single unit weight at `index`: the output is the source shifted so each pixel
// reads its neighbour at that kernel cell.
fn get_unit_kernel(index: usize) -> Vec<f32> {
    let mut matrix = vec![0.0; KERNEL * KERNEL];
    matrix[index] = 1.0;
    return matrix;
}

// A dense kernel of distinct positive weights summing to 1, exercising every weight at once.
fn get_dense_kernel() -> Vec<f32> {
    let weights: Vec<f32> = (0..KERNEL * KERNEL)
        .map(|index| 1.0 + (index % 7) as f32)
        .collect();
    let sum: f32 = weights.iter().sum();
    return weights.iter().map(|weight| weight / sum).collect();
}

fn convolve_on_cpu(matrix: &[f32]) -> Vec<u8> {
    let mut bitmap = create_bitmap(SIZE, SIZE, None);
    bitmap.data.copy_from_slice(&get_source_pixels());
    let bitmap = Arc::new(RwLock::new(bitmap));
    let region = create_bitmap_region(&bitmap, 0, 0, SIZE as i32, SIZE as i32);
    let mut out = vec![0u8; (SIZE * SIZE * 4) as usize];
    convolve_bitmap(
        &mut out,
        &region,
        &BitmapConvolutionOptions {
            matrix: matrix.to_vec(),
            matrix_x: KERNEL as i32,
            matrix_y: KERNEL as i32,
            divisor: Some(1.0),
            bias: None,
            edge: Some(BitmapEdgeMode::Clamp),
            preserve_alpha: Some(true),
        },
    );
    return out;
}

// Encodes one pass per kernel into a single frame, submits once, and reads every destination back.
fn convolve_on_gpu(test: &str, kernels: &[Vec<f32>]) -> Option<Vec<Vec<u8>>> {
    let host = create_test_headless_host(test)?;
    let mut state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
    let native = get_wgpu_render_state_native_device(&state);
    let format = Some(wgpu::TextureFormat::Rgba8Unorm);
    let size = f64::from(SIZE);
    let extent = wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
    };
    // Render targets are not copy destinations, so the pattern is uploaded into a texture of the
    // same shape that is, and the source target reads it.
    let mut source = create_wgpu_texture_render_target(&state, size, size, format, None, None);
    source.texture = native.device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    source.view = source
        .texture
        .create_view(&wgpu::TextureViewDescriptor::default());
    native.queue.write_texture(
        source.texture.as_image_copy(),
        &get_source_pixels(),
        wgpu::TexelCopyBufferLayout {
            offset: 0,
            bytes_per_row: Some(SIZE * 4),
            rows_per_image: None,
        },
        extent,
    );
    let dests: Vec<_> = kernels
        .iter()
        .map(|_| create_wgpu_texture_render_target(&state, size, size, format, None, None))
        .collect();
    begin_wgpu_frame(&mut state);
    for (kernel, dest) in kernels.iter().zip(&dests) {
        let effect = create_convolution_effect();
        {
            let mut effect = effect.write().unwrap();
            effect.matrix = kernel.clone();
            effect.matrix_x = KERNEL as f64;
            effect.matrix_y = KERNEL as f64;
            effect.divisor = Some(1.0);
        }
        apply_convolution_effect_large_kernel_to_wgpu(
            &mut state,
            &source,
            dest,
            &effect.read().unwrap(),
        );
    }
    submit_wgpu_frame(&mut state);
    let row = 256_u32.max(SIZE * 4);
    let mut results = Vec::new();
    for dest in &dests {
        let buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(row * SIZE),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = native
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        encoder.copy_texture_to_buffer(
            dest.texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: None,
                },
            },
            extent,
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
        let mut pixels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
        for y in 0..SIZE {
            let start = (y * row) as usize;
            pixels.extend_from_slice(&bytes[start..start + (SIZE * 4) as usize]);
        }
        results.push(pixels);
    }
    return Some(results);
}

// The largest per-channel difference between two images.
fn get_max_difference(actual: &[u8], expected: &[u8]) -> u8 {
    return actual
        .iter()
        .zip(expected)
        .map(|(a, e)| a.abs_diff(*e))
        .max()
        .unwrap_or(0);
}

mod apply_convolution_effect_large_kernel_to_wgpu {
    use super::*;

    // Four 15x15 kernels in one frame: unit weights at the first, last and an interior cell, and a
    // dense kernel. Each destination must match the CPU convolution with ITS kernel, and the passes
    // must differ from each other, so no pass ran with another pass's weights.
    #[test]
    fn keeps_each_encoded_pass_on_its_own_fifteen_by_fifteen_kernel() {
        let kernels = vec![
            get_unit_kernel(0),
            get_unit_kernel(KERNEL * KERNEL - 1),
            get_unit_kernel(7 * KERNEL + 3),
            get_dense_kernel(),
        ];
        let expected: Vec<_> = kernels
            .iter()
            .map(|kernel| convolve_on_cpu(kernel))
            .collect();
        for first in 0..expected.len() {
            for second in first + 1..expected.len() {
                assert!(
                    get_max_difference(&expected[first], &expected[second]) > 8,
                    "kernels {first} and {second} must give distinguishable pictures"
                );
            }
        }
        let test = "keeps_each_encoded_pass_on_its_own_fifteen_by_fifteen_kernel";
        let Some(actual) = convolve_on_gpu(test, &kernels) else {
            return;
        };
        for (index, (actual, expected)) in actual.iter().zip(&expected).enumerate() {
            let difference = get_max_difference(actual, expected);
            assert!(
                difference <= 1,
                "pass {index} differs from the CPU by {difference}"
            );
        }
    }
}
