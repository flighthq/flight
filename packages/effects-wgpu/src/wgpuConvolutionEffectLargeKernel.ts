import { unpackColorRgba } from '@flighthq/color/contract';
import type { ConvolutionEffect } from '@flighthq/effects/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type {
  WgpuBlendState,
  WgpuEffectRunner,
  WgpuRenderState,
  WgpuTextureFormat,
  WgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import { WgpuBufferUsage, WgpuShaderStage } from '@flighthq/render-wgpu/contract';

import type { WgpuEffectPipeline } from './types.ts';
import { initializeWgpuEffectPipeline } from './wgpuBitmapDisplacementEffect.ts';
import { EFFECT_VERTEX_WGSL, getWgpuEffectPassState } from './wgpuEffectPass.ts';
import { registerWgpuEffect } from './wgpuEffectRegistry.ts';

// Largest kernel the large WebGPU runner supports (a 15×15 = 225 weights).
export const MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE = 225;

// Large-kernel matrix convolution, up to 15×15: the same operation as the default convolution runner,
// registered separately so the 7×7 path stays as small as it is. The scalar header rides in the shared
// effect-pass uniform ring (group 0). The weights do not fit a ring slot, so every pass writes them into a
// uniform buffer of its own (group 2). Queue writes all land before the frame's submit, so a buffer shared
// between passes would hold only the last pass's weights when the GPU ran the earlier ones; one buffer per
// pass makes that impossible.
export function applyConvolutionEffectLargeKernelToWgpu(
  state: WgpuRenderState,
  source: Readonly<WgpuTextureRenderTarget>,
  dest: Readonly<WgpuTextureRenderTarget>,
  effect: Readonly<ConvolutionEffect>,
): void {
  const { matrix, matrixX, matrixY } = effect;
  if (matrixX <= 0 || matrixY <= 0) throw new Error('Convolution matrix dimensions must be positive');
  if (matrixX * matrixY > MAX_CONVOLUTION_EFFECT_WGPU_LARGE_KERNEL_SIZE)
    throw new Error(`Convolution kernel exceeds the WebGPU maximum of 15×15 (${matrixX}×${matrixY} given)`);
  const length = matrixX * matrixY;
  if (matrix.length < length) throw new Error('Convolution matrix does not match its declared dimensions');

  const bias = effect.bias ?? 0;
  const clampEdge = effect.clamp ?? true;
  const preserveAlpha = effect.preserveAlpha ?? true;
  const edgeColor = effect.color ?? 0;
  const divisor = effect.divisor ?? getAutoDivisor(matrix, length);

  const { device } = state;
  const fs = getWgpuEffectPassState(state);
  const pipeline = getLargeConvolutionPipeline(state, (dest as WgpuTextureRenderTarget).format);

  const weights = new Float32Array(LARGE_CONVOLUTION_WEIGHT_BYTES / 4);
  for (let i = 0; i < length; i++) weights[i] = matrix[i];
  const weightBuffer = device.createBuffer({
    size: LARGE_CONVOLUTION_WEIGHT_BYTES,
    usage: WgpuBufferUsage.UNIFORM | WgpuBufferUsage.COPY_DST,
  });
  device.queue.writeBuffer(weightBuffer, 0, weights);
  const weightBG = device.createBindGroup({
    layout: pipeline.pipeline.getBindGroupLayout(2),
    entries: [{ binding: 0, resource: { buffer: weightBuffer } }],
  });
  const sourceBG = device.createBindGroup({
    layout: fs.textureBGLayout,
    entries: [
      { binding: 0, resource: (source as WgpuTextureRenderTarget).view },
      { binding: 1, resource: fs.sampler },
    ],
  });

  const slotOffset = fs.acquireSlot();
  fs.writeSlot(slotOffset, (f32, i32) => {
    // texelSize at offset 0, matrixX and matrixY at 8 and 12, divisor and bias at 16 and 20, clampEdge and
    // preserveAlpha at 24 and 28, edgeColor at 32: the default runner's header.
    f32[0] = 1 / source.width;
    f32[1] = 1 / source.height;
    i32[2] = matrixX;
    i32[3] = matrixY;
    f32[4] = divisor;
    f32[5] = bias;
    i32[6] = clampEdge ? 1 : 0;
    i32[7] = preserveAlpha ? 1 : 0;
    unpackColorRgba(scratchEdgeColor, edgeColor);
    f32[8] = scratchEdgeColor[0];
    f32[9] = scratchEdgeColor[1];
    f32[10] = scratchEdgeColor[2];
    f32[11] = scratchEdgeColor[3];
  });

  const pass = fs.beginPass(dest as WgpuTextureRenderTarget, 'load');
  pass.setPipeline(pipeline.pipeline);
  pass.setBindGroup(0, fs.uniformBG, [slotOffset]);
  pass.setBindGroup(1, sourceBG);
  pass.setBindGroup(2, weightBG);
  pass.draw(6);
  pass.end();
}

// Registers the large-kernel runner under ConvolutionEffect, in place of the default 7×7 runner.
export function registerWgpuConvolutionEffectLargeKernel(state: WgpuRenderState): void {
  registerWgpuEffect(state, 'ConvolutionEffect', wgpuConvolutionEffectLargeKernelRunner);
}

export const wgpuConvolutionEffectLargeKernelRunner: WgpuEffectRunner = (ctx, effect) => {
  applyConvolutionEffectLargeKernelToWgpu(ctx.state, ctx.source, ctx.dest, effect as ConvolutionEffect);
};

// Sums the kernel weights; returns 1 when the sum is 0 (e.g. an edge-detect kernel) so the divide is safe.
function getAutoDivisor(matrix: ReadonlyArray<number>, length: number): number {
  let sum = 0;
  for (let i = 0; i < length; i++) sum += matrix[i];
  return sum === 0 ? 1 : sum;
}

// Pipelines are cached per (state, dest format); group 2 is the per-pass weight buffer.
function getLargeConvolutionPipeline(state: WgpuRenderState, format: WgpuTextureFormat): WgpuEffectPipeline {
  let byFormat = largeConvolutionPipelines.get(state);
  if (byFormat === undefined) {
    byFormat = new Map();
    largeConvolutionPipelines.set(state, byFormat);
  }
  let pipeline = byFormat.get(format);
  if (pipeline === undefined) {
    const fs = getWgpuEffectPassState(state);
    const { device } = state;
    const weightBGLayout = device.createBindGroupLayout({
      entries: [
        {
          binding: 0,
          visibility: WgpuShaderStage.FRAGMENT,
          buffer: {
            type: 'uniform',
            minBindingSize: LARGE_CONVOLUTION_WEIGHT_BYTES,
          },
        },
      ],
    });
    const shaderModule = device.createShaderModule({
      code: EFFECT_VERTEX_WGSL + LARGE_CONVOLUTION_FRAGMENT_WGSL,
    });
    const pipelineLayout = device.createPipelineLayout({
      bindGroupLayouts: [fs.uniformBGLayout, fs.textureBGLayout, weightBGLayout],
    });
    const gpuPipeline = device.createRenderPipeline({
      layout: pipelineLayout,
      vertex: { module: shaderModule, entryPoint: 'vs_main' },
      fragment: {
        module: shaderModule,
        entryPoint: 'fs_main',
        targets: [{ format, blend: REPLACE_BLEND }],
      },
      primitive: { topology: 'triangle-list' },
    });
    const _entity = allocateEntity<WgpuEffectPipeline>();
    initializeWgpuEffectPipeline(_entity, 'replace', gpuPipeline);
    pipeline = _entity;
    byFormat.set(format, pipeline);
  }
  return pipeline;
}

// The weights as ceil(225 / 4) = 57 vec4s; a uniform-space array needs the 16-byte element stride.
const LARGE_CONVOLUTION_WEIGHT_BYTES = 57 * 16;

const REPLACE_BLEND: WgpuBlendState = {
  color: { srcFactor: 'one', dstFactor: 'zero', operation: 'add' },
  alpha: { srcFactor: 'one', dstFactor: 'zero', operation: 'add' },
};

// Group 0 is the default runner's header (the ring slot); group 2 holds the packed weights, read as
// matrix[i / 4][i % 4].
const LARGE_CONVOLUTION_FRAGMENT_WGSL = /* wgsl */ `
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
}`;

const largeConvolutionPipelines = new WeakMap<WgpuRenderState, Map<WgpuTextureFormat, WgpuEffectPipeline>>();
// Reused across passes: the unpack writes into it on every draw, so it never escapes this module.
const scratchEdgeColor = new Float32Array(4);
