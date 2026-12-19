import { resolveCustomShaderEffectBitmapInput } from '@flighthq/effects/contract';
import type { CustomShaderEffect } from '@flighthq/effects/contract';
import {
  getDefaultWgpuBlendRealization,
  getWgpuSampler,
  WgpuShaderStage,
  bindWgpuBitmapTexture,
} from '@flighthq/render-wgpu/contract';
import type {
  WgpuBindGroupEntry,
  WgpuBindGroupLayoutEntry,
  WgpuEffectRunner,
  WgpuRenderPipeline,
  WgpuRenderState,
  WgpuTextureFormat,
} from '@flighthq/render-wgpu/contract';

import { applyWgpuEffectBlitPass } from './wgpuEffectBlitShader.ts';
import { EFFECT_VERTEX_WGSL, getWgpuEffectPassState } from './wgpuEffectPass.ts';
import { registerWgpuEffect } from './wgpuEffectRegistry.ts';

export interface WgpuCustomShaderEffectBindings {
  bitmapInputs: string[];
  uniformByteSize: number;
  uniforms: { name: string; byteOffset: number; valueCount: number; byteStride: number }[];
}

const shaders = new WeakMap<WgpuRenderState, Map<string, ReturnType<typeof compileShader>>>();

function compileShader(state: WgpuRenderState, code: string, bindings: WgpuCustomShaderEffectBindings) {
  const { device } = state;
  const ring = getWgpuEffectPassState(state);
  const { uniformByteSize: size } = bindings;
  const visibility = WgpuShaderStage.FRAGMENT;
  const entries: WgpuBindGroupLayoutEntry[] = [];
  for (let i = 0; i <= bindings.bitmapInputs.length; i++) {
    entries.push({ binding: 2 * i, visibility, texture: {} }, { binding: 2 * i + 1, visibility, sampler: {} });
  }
  const textureLayout = device.createBindGroupLayout({ entries });
  const uniformLayout = size ? ring.uniformBGLayout : device.createBindGroupLayout({ entries: [] });
  const uniformGroup = device.createBindGroup({
    layout: uniformLayout,
    entries: size ? [{ binding: 0, resource: { buffer: ring.uniformBuffer, size } }] : [],
  });
  const layout = device.createPipelineLayout({ bindGroupLayouts: [uniformLayout, textureLayout] });
  const vertex = { module: device.createShaderModule({ code: EFFECT_VERTEX_WGSL }), entryPoint: 'vs_main' };
  const module = device.createShaderModule({ code });
  const pipelines = new Map<string, WgpuRenderPipeline>();
  function pipeline(format: WgpuTextureFormat, preset: CustomShaderEffect['blendPreset'] = 'replace') {
    const key = format + ':' + preset;
    let result = pipelines.get(key);
    if (!result) {
      const blend =
        preset === 'replace'
          ? undefined
          : preset === 'erase'
            ? ({
                color: { srcFactor: 'zero', dstFactor: 'one-minus-src-alpha', operation: 'add' },
                alpha: { srcFactor: 'zero', dstFactor: 'one-minus-src-alpha', operation: 'add' },
              } as const)
            : preset === 'straight-alpha'
              ? ({
                  color: { srcFactor: 'src-alpha', dstFactor: 'one-minus-src-alpha', operation: 'add' },
                  alpha: { srcFactor: 'one', dstFactor: 'one-minus-src-alpha', operation: 'add' },
                } as const)
              : getDefaultWgpuBlendRealization(
                  preset === 'premul' || preset === 'premultiplied-alpha'
                    ? 'Normal'
                    : preset[0].toUpperCase() + preset.slice(1),
                );
      result = device.createRenderPipeline({
        layout,
        vertex,
        fragment: { module, targets: [{ format, blend }] },
        primitive: { topology: 'triangle-list' },
      });
      pipelines.set(key, result);
    }
    return result;
  }
  pipeline(state.format);
  return { bindings, pipeline, textureLayout, uniformGroup };
}

export function createWgpuCustomShaderEffectBindings(uniformByteSize: number): WgpuCustomShaderEffectBindings {
  return { bitmapInputs: [], uniformByteSize, uniforms: [] };
}

export function registerWgpuCustomShaderEffect(state: WgpuRenderState): void {
  registerWgpuEffect(state, 'CustomShaderEffect', wgpuCustomShaderEffectRunner, (state, intent) => {
    const effect = intent as CustomShaderEffect;
    const shader = shaders.get(state)?.get(effect.shaderKey);
    return (
      !!shader &&
      shader.bindings.bitmapInputs.every(
        (name) => effect.bitmapInputs?.[name] !== undefined || effect.chainInputs?.[name] !== undefined,
      )
    );
  });
}

/** Group 0 is the optional uniform block. Group 1 holds the primary texture and sampler,
 * followed by named texture/sampler pairs in registration order. */
export function registerWgpuCustomShaderSource(
  state: WgpuRenderState,
  shaderKey: string,
  fragmentSource: string,
  bindings: Readonly<WgpuCustomShaderEffectBindings>,
): void {
  const size = bindings.uniformByteSize;
  if (!Number.isSafeInteger(size) || size < 0 || size > 131072 || size % 4)
    throw new RangeError('Invalid uniform block size');
  const occupied = new Set<number>();
  for (const { byteOffset, byteStride, valueCount } of bindings.uniforms) {
    if (
      ![byteOffset, byteStride, valueCount].every(Number.isSafeInteger) ||
      byteOffset < 0 ||
      byteOffset % 4 ||
      byteStride < 4 ||
      byteStride % 4 ||
      valueCount < 1 ||
      byteOffset + (valueCount - 1) * byteStride + 4 > size
    )
      throw new RangeError('Invalid uniform range');
    for (let i = 0; i < valueCount; i++) {
      const offset = byteOffset + i * byteStride;
      if (occupied.has(offset)) throw new RangeError('Overlapping uniforms');
      occupied.add(offset);
    }
  }
  const shader = compileShader(state, fragmentSource, {
    bitmapInputs: bindings.bitmapInputs.slice(),
    uniformByteSize: size,
    uniforms: bindings.uniforms.map((item) => ({ ...item })),
  });
  let registry = shaders.get(state);
  if (!registry) shaders.set(state, (registry = new Map()));
  registry.set(shaderKey, shader);
}

const wgpuCustomShaderEffectRunner: WgpuEffectRunner = (ctx, intent) => {
  const effect = intent as CustomShaderEffect;
  const { state, source, dest } = ctx;
  const shader = shaders.get(state)?.get(effect.shaderKey);
  if (!shader) return applyWgpuEffectBlitPass(state, source, dest);
  const { bindings, uniformGroup, textureLayout } = shader;
  const views = [source.view];
  for (const name of bindings.bitmapInputs) {
    const step = effect.chainInputs?.[name];
    const bitmap = effect.bitmapInputs?.[name];
    const view =
      step !== undefined
        ? ctx.chainInputs?.get(step)?.view
        : bitmap
          ? bindWgpuBitmapTexture(state, resolveCustomShaderEffectBitmapInput(effect, name, bitmap)).view
          : undefined;
    if (!view) return applyWgpuEffectBlitPass(state, source, dest);
    views.push(view);
  }
  const ring = getWgpuEffectPassState(state);
  const entries: WgpuBindGroupEntry[] = [];
  views.forEach((view, index) => {
    const name = index === 0 ? '' : bindings.bitmapInputs[index - 1];
    const filter = effect.inputFilters?.[name] ?? 'linear';
    const wrap = effect.inputAddressModes?.[name] ?? 'clamp-to-edge';
    const sampler =
      filter === 'linear' && wrap === 'clamp-to-edge'
        ? ring.sampler
        : getWgpuSampler(state, filter, filter, wrap, wrap);
    entries.push({ binding: index * 2, resource: view }, { binding: index * 2 + 1, resource: sampler });
  });
  const group = state.device.createBindGroup({ layout: textureLayout, entries });
  const offsets: number[] = [];
  if (bindings.uniformByteSize) {
    const data = new Float32Array(bindings.uniformByteSize / 4);
    for (const binding of bindings.uniforms) {
      const value = effect.uniforms?.[binding.name];
      const values = typeof value === 'number' ? [value] : value;
      if (!values) continue;
      for (let i = 0; i < Math.min(binding.valueCount, values.length); i++)
        data[(binding.byteOffset + i * binding.byteStride) / 4] = values[i];
    }
    const offset = ring.acquireSpan(bindings.uniformByteSize);
    state.device.queue.writeBuffer(ring.uniformBuffer, offset, data.buffer);
    offsets.push(offset);
  }
  const pipeline = shader.pipeline(dest.format, effect.blendPreset);
  const pass = ring.beginPass(dest, 'load');
  pass.setPipeline(pipeline);
  pass.setBindGroup(0, uniformGroup, offsets);
  pass.setBindGroup(1, group);
  pass.draw(6);
  pass.end();
};

export function setWgpuCustomShaderEffectBitmapBinding(out: WgpuCustomShaderEffectBindings, name: string): void {
  if (!out.bitmapInputs.includes(name)) out.bitmapInputs.push(name);
}

export function setWgpuCustomShaderEffectUniformBinding(
  out: WgpuCustomShaderEffectBindings,
  name: string,
  byteOffset: number,
  valueCount: number,
  byteStride: number,
): void {
  const index = out.uniforms.findIndex((binding) => binding.name === name);
  out.uniforms[index < 0 ? out.uniforms.length : index] = { name, byteOffset, valueCount, byteStride };
}
