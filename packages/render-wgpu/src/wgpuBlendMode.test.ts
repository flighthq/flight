import { BlendMode } from '@flighthq/materials/contract';

import {
  createWgpuBlendRealization,
  explainWgpuBlendMode,
  getDefaultWgpuBlendRealization,
  getWgpuBlendRealizationKey,
  isWgpuBlendModeSupported,
  registerDefaultWgpuBlendModes,
  registerWgpuBlendMode,
  resolveWgpuBlendRealization,
  standardWgpuBlendRealizations,
} from './wgpuBlendMode.ts';
import { createWgpuOffscreenRenderState } from './wgpuRenderState.ts';
import { getWgpuPipeline } from './wgpuShader.ts';
import { createWgpuRenderStateForTest, installWgpuMock } from './wgpuTestHelper.ts';

beforeAll(() => {
  installWgpuMock();
});

const mode = 'test.blend';
const preserve = createWgpuBlendRealization('zero', 'one', 'add', 'zero', 'one', 'add');
const replaceAlpha = createWgpuBlendRealization('zero', 'one', 'add', 'one', 'zero', 'add');

describe('registerDefaultWgpuBlendModes', () => {
  it('explicitly installs all standard realizations with the existing per-channel values', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(isWgpuBlendModeSupported(state, BlendMode.Add)).toBe(false);
    registerDefaultWgpuBlendModes(state);

    for (const [mode, realization] of standardWgpuBlendRealizations()) {
      expect(isWgpuBlendModeSupported(state, mode)).toBe(true);
      expect(resolveWgpuBlendRealization(state, mode)).toEqual(realization);
      expect(realization).toEqual(getDefaultWgpuBlendRealization(mode));
    }
  });
});

describe('registerWgpuBlendMode', () => {
  it('copies the realization, isolates states, and falls back to Normal with an explanation', async () => {
    const owner = await createWgpuRenderStateForTest();
    const other = createWgpuOffscreenRenderState(owner.deviceState, { format: owner.format });
    expect(explainWgpuBlendMode(owner, mode)).toMatch(/using normal blending/);
    expect(resolveWgpuBlendRealization(owner, mode)).toEqual(getDefaultWgpuBlendRealization(BlendMode.Normal));
    const blend = { color: { ...preserve.color }, alpha: { ...preserve.alpha } };
    registerWgpuBlendMode(owner, mode, blend);
    blend.color.srcFactor = 'one';

    expect(explainWgpuBlendMode(owner, mode)).toBeNull();
    expect(resolveWgpuBlendRealization(owner, mode)).toEqual(preserve);
    expect(isWgpuBlendModeSupported(other, mode)).toBe(false);
  });

  it('separates replacements by realized alpha and shares identical GPU pipelines', async () => {
    const owner = await createWgpuRenderStateForTest();
    const other = createWgpuOffscreenRenderState(owner.deviceState, { format: owner.format });
    const fallback = getWgpuPipeline(owner, mode, 'normal');
    expect(fallback).toBe(getWgpuPipeline(owner, null, 'normal'));

    registerWgpuBlendMode(owner, mode, preserve);
    registerWgpuBlendMode(other, 'test.alias', preserve);
    const first = getWgpuPipeline(owner, mode, 'normal');
    expect(first).not.toBe(fallback);
    expect(getWgpuPipeline(other, 'test.alias', 'normal')).toBe(first);

    registerWgpuBlendMode(owner, mode, replaceAlpha);
    expect(getWgpuBlendRealizationKey(preserve)).not.toBe(getWgpuBlendRealizationKey(replaceAlpha));
    expect(getWgpuPipeline(owner, mode, 'normal')).not.toBe(first);
    expect(getWgpuPipeline(other, 'test.alias', 'normal')).toBe(first);
  });
});
