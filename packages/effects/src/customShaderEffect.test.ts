import { createBitmap } from '@flighthq/bitmap/contract';

import {
  createCustomShaderEffect,
  initializeCustomShaderEffect,
  setCustomShaderEffectBitmapInput,
  setCustomShaderEffectBitmapInputFlipY,
  resolveCustomShaderEffectBitmapInput,
  setCustomShaderEffectBlend,
  setCustomShaderEffectChainInput,
  setCustomShaderEffectInputSampling,
} from './customShaderEffect.ts';

describe('createCustomShaderEffect', () => {
  it('carries options', () => {
    expect(createCustomShaderEffect({ shaderKey: 'myEffect', uniforms: { intensity: 0.5 } })).toMatchObject({
      shaderKey: 'myEffect',
      uniforms: { intensity: 0.5 },
    });
  });

  it('tags the intent type', () => {
    expect(createCustomShaderEffect({ shaderKey: 'test' }).kind).toBe('CustomShaderEffect');
  });

  it('carries named bitmap inputs', () => {
    const bitmap = createBitmap(1, 1, 0xff0000ff);

    expect(createCustomShaderEffect({ bitmapInputs: { u_mask: bitmap }, shaderKey: 'myEffect' }).bitmapInputs).toEqual({
      u_mask: bitmap,
    });
  });
});
describe('initializeCustomShaderEffect', () => {
  it('is the construction initializer of createCustomShaderEffect', () => {
    expect(typeof initializeCustomShaderEffect).toBe('function');
  });
});

describe('resolveCustomShaderEffectBitmapInput', () => {
  it('uses the source directly unless the sampler requests a flip', () => {
    const bitmap = createBitmap(1, 1, 0xff0000ff);
    const effect = createCustomShaderEffect({ shaderKey: 'plain', bitmapInputs: { mask: bitmap } });
    expect(resolveCustomShaderEffectBitmapInput(effect, 'mask', bitmap)).toBe(bitmap);
  });
});

describe('setCustomShaderEffectBitmapInput', () => {
  it('adds and replaces named inputs without dropping the other names', () => {
    const effect = createCustomShaderEffect({ shaderKey: 'myEffect' });
    const first = createBitmap(1, 1, 0xff0000ff);
    const replacement = createBitmap(1, 1, 0x00ff00ff);
    const other = createBitmap(1, 1, 0x0000ffff);

    setCustomShaderEffectBitmapInput(effect, 'u_mask', first);
    setCustomShaderEffectBitmapInput(effect, 'u_other', other);
    setCustomShaderEffectBitmapInput(effect, 'u_mask', replacement);

    expect(effect.bitmapInputs).toEqual({ u_mask: replacement, u_other: other });
  });
});

describe('setCustomShaderEffectBitmapInputFlipY', () => {
  it('keeps the source intact and refreshes the same inverted input when the source changes', () => {
    const effect = createCustomShaderEffect({ shaderKey: 'rows' });
    const bitmap = createBitmap(1, 2, 0xff0000ff);
    bitmap.data.set([0, 0, 255, 255], 4);
    setCustomShaderEffectBitmapInputFlipY(effect, 'mask', true);
    const flipped = resolveCustomShaderEffectBitmapInput(effect, 'mask', bitmap);
    expect([...flipped.data]).toEqual([0, 0, 255, 255, 255, 0, 0, 255]);
    expect(resolveCustomShaderEffectBitmapInput(effect, 'other', bitmap)).toBe(bitmap);
    bitmap.data.set([0, 255, 0, 255], 4);
    bitmap.version++;
    expect(resolveCustomShaderEffectBitmapInput(effect, 'mask', bitmap)).toBe(flipped);
    expect([...flipped.data]).toEqual([0, 255, 0, 255, 255, 0, 0, 255]);
    setCustomShaderEffectBitmapInputFlipY(effect, 'mask', false);
    expect(resolveCustomShaderEffectBitmapInput(effect, 'mask', bitmap)).toBe(bitmap);
    expect(bitmap.data[0]).toBe(255);
  });
});
describe('setCustomShaderEffectBlend', () => {
  it('preserves valid settings on failure and restores defaults', () => {
    const effect = createCustomShaderEffect({ shaderKey: 'a' });
    for (const preset of [
      'replace',
      'premul',
      'add',
      'erase',
      'straight-alpha',
      'premultiplied-alpha',
      'normal',
      'multiply',
      'screen',
      'darken',
      'lighten',
      'subtract',
    ]) {
      expect(setCustomShaderEffectBlend(effect, preset)).toBe(true);
      expect(setCustomShaderEffectBlend(effect, 'bad')).toBe(false);
      expect(effect.blendPreset).toBe(preset);
    }
    expect(setCustomShaderEffectBlend(effect, '')).toBe(true);
    expect(effect.blendPreset).toBeUndefined();
  });
});

describe('setCustomShaderEffectChainInput', () => {
  it('replaces a named bitmap or source without duplicate samplers', () => {
    const bitmap = createBitmap(1, 1, 0xffffffff);
    const effect = createCustomShaderEffect({ shaderKey: 'demo', bitmapInputs: { mask: bitmap } });
    setCustomShaderEffectChainInput(effect, 'mask', '');
    setCustomShaderEffectChainInput(effect, 'mask', 'first');
    expect(effect.chainInputs).toEqual({ mask: 'first' });
    expect(effect.bitmapInputs).toEqual({});
    setCustomShaderEffectBitmapInput(effect, 'mask', bitmap);
    expect(effect.chainInputs).toEqual({});
  });
});

describe('setCustomShaderEffectInputSampling', () => {
  it('configures independent slots atomically', () => {
    const effect = createCustomShaderEffect({ shaderKey: 'a' });
    expect(setCustomShaderEffectInputSampling(effect, '', 'linear', 'clamp-to-edge')).toBe(true);
    expect(setCustomShaderEffectInputSampling(effect, 'mask', 'nearest', 'repeat')).toBe(true);
    expect(setCustomShaderEffectInputSampling(effect, 'mask', 'linear', 'invalid')).toBe(false);
    expect(effect.inputFilters).toEqual({ '': 'linear', mask: 'nearest' });
    expect(effect.inputAddressModes).toEqual({ '': 'clamp-to-edge', mask: 'repeat' });
  });
});
