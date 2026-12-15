//! flight-compiler: target-native

//! The WGPU convolution effect measured on a real adapter against the CPU bitmap convolution. With
//! `preserve_alpha` both keep the convolved colour and restore the source alpha; the noop device the
//! effects-wgpu tests use validates calls but draws nothing, so the pixel proof lives here beside
//! the headless host's adapter rig.

use std::sync::{Arc, RwLock};

use flight_bitmap::{
    BitmapConvolutionOptions, convolve_bitmap, create_bitmap, create_bitmap_region,
};
use flight_effects::create_convolution_effect;
use flight_effects_wgpu::contract::apply_convolution_effect_to_wgpu;
use flight_host_headless::*;
use flight_render_wgpu::*;

use crate::support::*;

const SIZE: u32 = 4;
// A premultiplied half-transparent pixel: every channel below its alpha.
const SOURCE: [u8; 4] = [100, 60, 20, 128];

// The CPU reference: the same kernel over a uniform SIZE x SIZE bitmap of SOURCE.
fn convolve_on_cpu(matrix: &[f32], preserve_alpha: bool) -> [u8; 4] {
    let mut bitmap = create_bitmap(SIZE, SIZE, None);
    for pixel in bitmap.data.chunks_mut(4) {
        pixel.copy_from_slice(&SOURCE);
    }
    let bitmap = Arc::new(RwLock::new(bitmap));
    let region = create_bitmap_region(&bitmap, 0, 0, SIZE as i32, SIZE as i32);
    let mut out = vec![0u8; (SIZE * SIZE * 4) as usize];
    convolve_bitmap(
        &mut out,
        &region,
        &BitmapConvolutionOptions {
            matrix: matrix.to_vec(),
            matrix_x: 3,
            matrix_y: 3,
            divisor: Some(1.0),
            bias: None,
            edge: None,
            preserve_alpha: Some(preserve_alpha),
        },
    );
    return out[..4].try_into().unwrap();
}

// Runs the WGPU effect over a uniform SIZE x SIZE target cleared to SOURCE and reads back pixel 0.
fn convolve_on_gpu(test: &str, matrix: &[f32], preserve_alpha: bool) -> Option<[u8; 4]> {
    let host = create_test_headless_host(test)?;
    let mut state = create_wgpu_render_state(get_headless_host_wgpu_device(&host).unwrap(), None);
    let native = get_wgpu_render_state_native_device(&state);
    let format = Some(wgpu::TextureFormat::Rgba8Unorm);
    let size = f64::from(SIZE);
    let source = create_wgpu_texture_render_target(&state, size, size, format, None, None);
    let dest = create_wgpu_texture_render_target(&state, size, size, format, None, None);
    let mut encoder = native
        .device
        .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
    let clear = wgpu::Color {
        r: f64::from(SOURCE[0]) / 255.0,
        g: f64::from(SOURCE[1]) / 255.0,
        b: f64::from(SOURCE[2]) / 255.0,
        a: f64::from(SOURCE[3]) / 255.0,
    };
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: None,
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &source.view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(clear),
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    }));
    native.queue.submit([encoder.finish()]);
    let effect = create_convolution_effect();
    {
        let mut effect = effect.write().unwrap();
        effect.matrix = matrix.to_vec();
        effect.matrix_x = 3.0;
        effect.matrix_y = 3.0;
        effect.divisor = Some(1.0);
        effect.preserve_alpha = Some(preserve_alpha);
    }
    begin_wgpu_frame(&mut state);
    apply_convolution_effect_to_wgpu(&mut state, &source, &dest, &effect.read().unwrap());
    submit_wgpu_frame(&mut state);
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
        dest.texture.as_image_copy(),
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
    return Some(bytes[..4].try_into().unwrap());
}

fn is_near(actual: [u8; 4], expected: [u8; 4]) -> bool {
    return actual.iter().zip(expected).all(|(a, e)| a.abs_diff(e) <= 1);
}

mod apply_convolution_effect_to_wgpu {
    use super::*;

    // Half-weight kernel over a uniform image: the convolved colour halves. Preserving alpha keeps
    // that halved colour and restores the source alpha on the CPU, so the GPU must too, rather than
    // re-scaling the colour back up by the alpha ratio.
    #[test]
    fn keeps_the_convolved_colour_and_restores_source_alpha_like_the_cpu() {
        let matrix = [0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0];
        let cpu = convolve_on_cpu(&matrix, true);
        assert_eq!(cpu, [50, 30, 10, 128]);
        let test = "keeps_the_convolved_colour_and_restores_source_alpha_like_the_cpu";
        let Some(gpu) = convolve_on_gpu(test, &matrix, true) else {
            return;
        };
        assert!(is_near(gpu, cpu), "gpu {gpu:?} != cpu {cpu:?}");
    }

    // Without preserving alpha the kernel halves alpha too, on both.
    #[test]
    fn convolves_alpha_with_the_colour_when_alpha_is_not_preserved() {
        let matrix = [0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0];
        let cpu = convolve_on_cpu(&matrix, false);
        assert_eq!(cpu, [50, 30, 10, 64]);
        let test = "convolves_alpha_with_the_colour_when_alpha_is_not_preserved";
        let Some(gpu) = convolve_on_gpu(test, &matrix, false) else {
            return;
        };
        assert!(is_near(gpu, cpu), "gpu {gpu:?} != cpu {cpu:?}");
    }
}
