//! flight-compiler: target-native

// flight-lint: allow-file(contract-vocabulary) D17 native wgpu binding: the recipe takes host-supplied wgpu targets
//! Large-kernel matrix convolution, up to 15x15 (TS `wgpuConvolutionEffectLargeKernel.ts`). The same
//! operation as the default convolution runner, registered separately so the 7x7 path stays as
//! small as it is: a caller that needs larger kernels opts in with
//! `register_wgpu_convolution_effect_large_kernel`.
//!
//! The scalar header rides in the shared effect-pass uniform ring (group 0). The weights do not fit
//! a ring slot, so every pass writes them into a uniform buffer of its own (group 2). Queue writes
//! all land before the frame's submit, so a buffer shared between passes would hold only the last
//! pass's weights when the GPU ran the earlier ones; one buffer per pass makes that impossible.

use flight_color::unpack_color_rgba;
use flight_effects::{ConvolutionEffect, Effect};
use flight_entity::{Ref, throw_error};
use flight_render_wgpu::{
    WgpuEffectContext, WgpuRenderState, WgpuTextureRenderTarget,
    get_wgpu_render_state_native_device, write_wgpu_buffer_recorded,
};

use crate::types::*;
use crate::wgpu_bitmap_displacement_effect::initialize_wgpu_effect_pipeline;
use crate::wgpu_effect_pass::{EFFECT_VERTEX_WGSL, get_wgpu_effect_pass_state};
use crate::wgpu_effect_registry::register_wgpu_effect;
use crate::wgpu_effect_runner_support::downcast_wgpu_effect;
use crate::wgpu_effect_runtime::{
    create_wgpu_effect_pipeline_layout, create_wgpu_effect_render_pipeline,
    create_wgpu_effect_shader_module, create_wgpu_effect_texture_bind_group,
    draw_wgpu_effect_fullscreen_quad, get_wgpu_effect_blend_state, get_wgpu_effect_format_pipeline,
    set_wgpu_effect_pass_bind_group, set_wgpu_effect_pass_pipeline,
};

/// Largest kernel the large WebGPU runner supports, a 15x15 = 225 weights (TS
/// `MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE`).
pub const MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE: u32 = 225;

/// Applies a `ConvolutionEffect` of up to 15x15 from `source` into `dest` (TS
/// `applyConvolutionEffectLargeKernelToWgpu`). Panics (TS throws) when the dimensions are not positive,
/// exceed 15x15, or outrun the matrix.
// flight-lint: allow(f64) pixel-valued effect parameters are f64 CPU values (foreman-66f8c2c6), computed in f64 and narrowed once into the f32 uniform slot
pub fn apply_convolution_effect_large_kernel_to_wgpu(
    state: &mut WgpuRenderState,
    source: &WgpuTextureRenderTarget,
    dest: &WgpuTextureRenderTarget,
    effect: &ConvolutionEffect,
) {
    let matrix_x = effect.matrix_x;
    let matrix_y = effect.matrix_y;
    if matrix_x <= 0.0 || matrix_y <= 0.0 {
        throw_error("Convolution matrix dimensions must be positive");
    }
    if matrix_x * matrix_y > MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE as f64 {
        throw_error(&format!(
            "Convolution kernel exceeds the WebGPU maximum of 15×15 ({}×{} given)",
            crate::wgpu_effect_runtime::format_wgpu_effect_number(matrix_x),
            crate::wgpu_effect_runtime::format_wgpu_effect_number(matrix_y)
        ));
    }
    let length = (matrix_x * matrix_y) as usize;
    if effect.matrix.len() < length {
        throw_error("Convolution matrix does not match its declared dimensions");
    }

    let bias = effect.bias.unwrap_or(0.0);
    let clamp_edge = effect.clamp.unwrap_or(true);
    let preserve_alpha = effect.preserve_alpha.unwrap_or(true);
    let edge_color = effect.color.unwrap_or(0);
    let divisor = effect
        .divisor
        .unwrap_or_else(|| get_auto_divisor(&effect.matrix, length));
    let width = source.width as f32;
    let height = source.height as f32;

    let native = get_wgpu_render_state_native_device(state);
    let fs = get_wgpu_effect_pass_state(state);
    let pipeline = get_large_convolution_pipeline(state, dest.format);
    let pipeline = pipeline.read().unwrap().pipeline.clone();

    let mut weights = [0_u8; LARGE_CONVOLUTION_WEIGHT_BYTES as usize];
    for (index, weight) in effect.matrix[..length].iter().enumerate() {
        weights[index * 4..index * 4 + 4].copy_from_slice(&weight.to_ne_bytes());
    }
    let weight_buffer = native.device.create_buffer(&wgpu::BufferDescriptor {
        label: None,
        size: LARGE_CONVOLUTION_WEIGHT_BYTES,
        usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    write_wgpu_buffer_recorded(&native, &weight_buffer, 0, &weights);
    let weight_bind_group = native.device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(2),
        entries: &[wgpu::BindGroupEntry {
            binding: 0,
            resource: weight_buffer.as_entire_binding(),
        }],
    });
    let source_bind_group = create_wgpu_effect_texture_bind_group(
        &native,
        &fs.texture_bind_group_layout,
        &source.view,
        &fs.sampler,
    );

    let slot_offset = (fs.acquire_slot)(state);
    (fs.write_slot)(state, slot_offset, &mut |f32, i32| {
        // texelSize at offset 0, matrixX and matrixY at 8 and 12, divisor and bias at 16 and 20,
        // clampEdge and preserveAlpha at 24 and 28, edgeColor at 32: the default runner's header.
        f32[0] = 1.0 / width;
        f32[1] = 1.0 / height;
        i32[2] = matrix_x as i32;
        i32[3] = matrix_y as i32;
        f32[4] = divisor;
        f32[5] = bias;
        i32[6] = if clamp_edge { 1 } else { 0 };
        i32[7] = if preserve_alpha { 1 } else { 0 };
        let mut edge = [0.0_f32; 4];
        unpack_color_rgba(&mut edge, edge_color);
        f32[8..12].copy_from_slice(&edge);
    });

    let mut pass = (fs.begin_pass)(state, Some(dest), wgpu::LoadOp::Load);
    set_wgpu_effect_pass_pipeline(&native, &mut pass, &pipeline);
    set_wgpu_effect_pass_bind_group(
        &native,
        &mut pass,
        0,
        &fs.uniform_bind_group,
        &[slot_offset],
    );
    set_wgpu_effect_pass_bind_group(&native, &mut pass, 1, &source_bind_group, &[]);
    set_wgpu_effect_pass_bind_group(&native, &mut pass, 2, &weight_bind_group, &[]);
    draw_wgpu_effect_fullscreen_quad(&native, pass);
}

// Sums the kernel weights; returns 1 when the sum is 0 (e.g. an edge-detect kernel) so the divide
// is safe.
fn get_auto_divisor(matrix: &[f32], length: usize) -> f32 {
    let mut sum = 0.0;
    for value in matrix.iter().take(length) {
        sum += value;
    }
    return if sum == 0.0 { 1.0 } else { sum };
}

// Pipelines are cached per (state, dest format); group 2 is the per-pass weight buffer.
fn get_large_convolution_pipeline(
    state: &mut WgpuRenderState,
    format: wgpu::TextureFormat,
) -> Ref<WgpuEffectPipeline> {
    return get_wgpu_effect_format_pipeline(state, "largeConvolution", format, |state| {
        let fs = get_wgpu_effect_pass_state(state);
        let native = get_wgpu_render_state_native_device(state);
        let weight_layout =
            native
                .device
                .create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
                    label: None,
                    entries: &[wgpu::BindGroupLayoutEntry {
                        binding: 0,
                        visibility: wgpu::ShaderStages::FRAGMENT,
                        ty: wgpu::BindingType::Buffer {
                            ty: wgpu::BufferBindingType::Uniform,
                            has_dynamic_offset: false,
                            min_binding_size: wgpu::BufferSize::new(LARGE_CONVOLUTION_WEIGHT_BYTES),
                        },
                        count: None,
                    }],
                });
        let shader_module = create_wgpu_effect_shader_module(
            &native,
            &format!("{EFFECT_VERTEX_WGSL}{LARGE_CONVOLUTION_FRAGMENT_WGSL}"),
        );
        let pipeline_layout = create_wgpu_effect_pipeline_layout(
            &native,
            &[
                &fs.uniform_bind_group_layout,
                &fs.texture_bind_group_layout,
                &weight_layout,
            ],
        );
        let gpu_pipeline = create_wgpu_effect_render_pipeline(
            &native,
            &pipeline_layout,
            &shader_module,
            format,
            get_wgpu_effect_blend_state(WgpuEffectBlendMode::Replace),
        );
        let mut entity = WgpuEffectPipeline {
            runtime: flight_entity::EntityRuntimeSlot::default(),
            pipeline: gpu_pipeline.clone(),
            blend_mode: WgpuEffectBlendMode::Replace,
            compile_for_format: None,
            variants: None,
        };
        initialize_wgpu_effect_pipeline(&mut entity, WgpuEffectBlendMode::Replace, gpu_pipeline);
        return entity;
    });
}

/// Registers the large-kernel runner under `ConvolutionEffect`, in place of the default 7x7 runner
/// (TS `registerWgpuConvolutionEffectLargeKernel`).
pub fn register_wgpu_convolution_effect_large_kernel(state: &mut WgpuRenderState) {
    register_wgpu_effect(
        state,
        "ConvolutionEffect",
        wgpu_convolution_effect_large_kernel_runner,
        None,
    );
}

/// The large-kernel `ConvolutionEffect` runner (TS `wgpuConvolutionEffectLargeKernelRunner`).
pub fn wgpu_convolution_effect_large_kernel_runner(
    ctx: &mut WgpuEffectContext<'_>,
    effect: &dyn Effect,
) {
    let effect =
        downcast_wgpu_effect::<ConvolutionEffect>(effect, "wgpuConvolutionEffectLargeKernelRunner");
    let source = ctx.source.read().unwrap();
    let dest = ctx.dest.read().unwrap();
    apply_convolution_effect_large_kernel_to_wgpu(ctx.state, &source, &dest, effect);
}

// The weights as ceil(225 / 4) = 57 vec4s; a uniform-space array needs the 16-byte element stride.
const LARGE_CONVOLUTION_WEIGHT_BYTES: u64 = 57 * 16;

// Group 0 is the default runner's header (the ring slot); group 2 holds the packed weights, read as
// matrix[i / 4][i % 4].
const LARGE_CONVOLUTION_FRAGMENT_WGSL: &str = r#"
struct Uniforms {
  texelSize : vec2f,
  matrixX : i32,
  matrixY : i32,
  divisor : f32,
  bias : f32,
  clampEdge : i32,
  preserveAlpha : i32,
  edgeColor : vec4f,
}
struct Weights {
  matrix : array<vec4f, 57>,
}
@group(0) @binding(0) var<uniform> uni : Uniforms;
@group(1) @binding(0) var tex : texture_2d<f32>;
@group(1) @binding(1) var smp : sampler;
@group(2) @binding(0) var<uniform> weights : Weights;

fn sampleAt(uv : vec2f) -> vec4f {
  if (uni.clampEdge != 0) {
    return textureSampleLevel(tex, smp, clamp(uv, vec2f(0.0), vec2f(1.0)), 0.0);
  }
  if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0) {
    return uni.edgeColor;
  }
  return textureSampleLevel(tex, smp, uv, 0.0);
}

@fragment
fn fs_main(@location(0) uv : vec2f) -> @location(0) vec4f {
  let offsetX = uni.matrixX / 2;
  let offsetY = uni.matrixY / 2;
  var sum = vec4f(0.0);
  for (var ky : i32 = 0; ky < uni.matrixY; ky++) {
    for (var kx : i32 = 0; kx < uni.matrixX; kx++) {
      let index = ky * uni.matrixX + kx;
      let weight = weights.matrix[index / 4][index % 4];
      let off = vec2f(f32(kx - offsetX), f32(ky - offsetY)) * uni.texelSize;
      sum += sampleAt(uv + off) * weight;
    }
  }
  sum = sum / uni.divisor;
  sum += uni.bias / 255.0;
  sum = clamp(sum, vec4f(0.0), vec4f(1.0));
  if (uni.preserveAlpha != 0) {
    // Keep the convolved color and restore the source alpha, as the CPU and GL paths do.
    sum.a = textureSampleLevel(tex, smp, uv, 0.0).a;
  }
  return sum;
}"#;
