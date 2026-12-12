import { BlendMode } from '@flighthq/materials/contract';

import {
  createWgpuBlendComponentRealization,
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

describe('createWgpuBlendComponentRealization', () => {
  it('copies the two factors and the operation into a plain descriptor', () => {
    expect(createWgpuBlendComponentRealization('src-alpha', 'one-minus-src-alpha', 'subtract')).toEqual({
      srcFactor: 'src-alpha',
      dstFactor: 'one-minus-src-alpha',
      operation: 'subtract',
    });
  });
});

describe('createWgpuBlendRealization', () => {
  it('keeps independent color and alpha components', () => {
    expect(replaceAlpha.color).toEqual({ srcFactor: 'zero', dstFactor: 'one', operation: 'add' });
    expect(replaceAlpha.alpha).toEqual({ srcFactor: 'one', dstFactor: 'zero', operation: 'add' });
  });
});

describe('explainWgpuBlendMode', () => {
  it('reports the normal fallback until a mode has a realization', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(explainWgpuBlendMode(state, mode)).toMatch(/using normal blending/);
    registerWgpuBlendMode(state, mode, preserve);
    expect(explainWgpuBlendMode(state, mode)).toBeNull();
  });
});

describe('getDefaultWgpuBlendRealization', () => {
  it('resolves the canonical normal fallback for an unknown key', () => {
    expect(getDefaultWgpuBlendRealization(mode)).toEqual(getDefaultWgpuBlendRealization(BlendMode.Normal));
  });
});

describe('getWgpuBlendRealizationKey', () => {
  it('includes the alpha component even when the color component matches', () => {
    expect(getWgpuBlendRealizationKey(preserve)).not.toBe(getWgpuBlendRealizationKey(replaceAlpha));
  });
});

describe('isWgpuBlendModeSupported', () => {
  it('checks registration on the specified state', async () => {
    const owner = await createWgpuRenderStateForTest();
    const other = createWgpuOffscreenRenderState(owner.deviceState, { format: owner.format });

    registerWgpuBlendMode(owner, mode, preserve);

    expect(isWgpuBlendModeSupported(owner, mode)).toBe(true);
    expect(isWgpuBlendModeSupported(other, mode)).toBe(false);
  });
});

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
  it('copies the realization before storing it', async () => {
    const owner = await createWgpuRenderStateForTest();
    const blend = { color: { ...preserve.color }, alpha: { ...preserve.alpha } };
    registerWgpuBlendMode(owner, mode, blend);
    blend.color.srcFactor = 'one';

    expect(resolveWgpuBlendRealization(owner, mode)).toEqual(preserve);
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
    expect(getWgpuPipeline(owner, mode, 'normal')).not.toBe(first);
    expect(getWgpuPipeline(other, 'test.alias', 'normal')).toBe(first);
  });
});

describe('resolveWgpuBlendRealization', () => {
  it('uses normal blending for an unregistered mode', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(resolveWgpuBlendRealization(state, mode)).toEqual(getDefaultWgpuBlendRealization(BlendMode.Normal));
  });
});

describe('standardWgpuBlendRealizations', () => {
  it('returns independent tables for preset construction', () => {
    const table = standardWgpuBlendRealizations();
    expect(table.get(BlendMode.Add)?.color.dstFactor).toBe('one');
    expect(table).not.toBe(standardWgpuBlendRealizations());
  });
});
