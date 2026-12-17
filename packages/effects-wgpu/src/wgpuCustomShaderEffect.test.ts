import { createCustomShaderEffect } from '@flighthq/effects/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';

import {
  createWgpuCustomShaderEffectBindings,
  registerWgpuCustomShaderEffect,
  registerWgpuCustomShaderSource,
  setWgpuCustomShaderEffectBitmapBinding,
  setWgpuCustomShaderEffectUniformBinding,
} from './wgpuCustomShaderEffect.ts';
import { getWgpuEffectPassState } from './wgpuEffectPass.ts';
import { getWgpuEffectRunner, isWgpuEffectResolvable } from './wgpuEffectRegistry.ts';

beforeAll(() => installWgpuMock());

describe('createWgpuCustomShaderEffectBindings', () => {
  it('starts with no bindings', () => {
    expect(createWgpuCustomShaderEffectBindings(0)).toEqual({ uniformByteSize: 0, bitmapInputs: [], uniforms: [] });
  });
});
describe('registerWgpuCustomShaderEffect', () => {
  it('resolves chain samplers and packs draws into distinct uniform spans', async () => {
    const state = await createWgpuRenderStateForTest();
    registerWgpuCustomShaderEffect(state);
    const bindings = createWgpuCustomShaderEffectBindings(512);
    setWgpuCustomShaderEffectBitmapBinding(bindings, 'early');
    setWgpuCustomShaderEffectUniformBinding(bindings, 'level', 256, 1, 4);
    registerWgpuCustomShaderSource(
      state,
      'mix',
      '@fragment fn main() -> @location(0) vec4f {return vec4f(1.);}',
      bindings,
    );
    const effect = createCustomShaderEffect({
      shaderKey: 'mix',
      chainInputs: { early: 'first' },
      uniforms: { level: 0.5 },
    });
    expect(isWgpuEffectResolvable(state, effect)).toBe(true);
    const ring = getWgpuEffectPassState(state);
    expect(ring.acquireSpan(512)).toBe(0);
    expect(ring.acquireSlot()).toBe(512);
    expect(getWgpuEffectRunner(state, effect.kind)).not.toBeNull();
  });
});
describe('registerWgpuCustomShaderSource', () => {
  it('rejects overlapping byte ranges', async () => {
    const state = await createWgpuRenderStateForTest();
    const bindings = createWgpuCustomShaderEffectBindings(16);
    setWgpuCustomShaderEffectUniformBinding(bindings, 'a', 0, 2, 4);
    setWgpuCustomShaderEffectUniformBinding(bindings, 'b', 4, 1, 4);
    expect(() => registerWgpuCustomShaderSource(state, 'mix', '', bindings)).toThrow(/Overlapping/);
  });
});
describe('setWgpuCustomShaderEffectBitmapBinding', () => {
  it('keeps texture slots in insertion order', () => {
    const bindings = createWgpuCustomShaderEffectBindings(0);
    for (const key of ['mask', 'first', 'mask']) setWgpuCustomShaderEffectBitmapBinding(bindings, key);
    expect(bindings.bitmapInputs).toEqual(['mask', 'first']);
  });
});
describe('setWgpuCustomShaderEffectUniformBinding', () => {
  it('replaces a binding by name', () => {
    const bindings = createWgpuCustomShaderEffectBindings(16);
    for (const offset of [0, 4]) setWgpuCustomShaderEffectUniformBinding(bindings, 'a', offset, 1, 4);
    expect(bindings.uniforms).toEqual([{ name: 'a', byteOffset: 4, valueCount: 1, byteStride: 4 }]);
  });
});
