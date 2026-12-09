import { createColorScaleBias } from '@flighthq/materials/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderPassViewport,
  installWgpuMock,
} from '@flighthq/render-wgpu/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { beforeAll, describe, expect, it } from 'vitest';

import { getWgpuRenderProxy2DColorMatrix, writeWgpuRenderProxy2DClipMatrix } from './wgpuRenderProxy2DDraw.ts';

function proxy(overrides: Partial<RenderProxy2D>): RenderProxy2D {
  return {
    colorMatrix: null,
    colorScaleBias: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    ...overrides,
  } as unknown as RenderProxy2D;
}

beforeAll(() => {
  installWgpuMock();
});

describe('getWgpuRenderProxy2DColorMatrix', () => {
  it('returns the full matrix, the scale/bias diagonal, or null', () => {
    const full = new Float32Array(20).fill(2);
    expect(getWgpuRenderProxy2DColorMatrix(proxy({ colorMatrix: full }))).toBe(full);
    expect(getWgpuRenderProxy2DColorMatrix(proxy({}))).toBeNull();
    const diagonal = getWgpuRenderProxy2DColorMatrix(
      proxy({ colorScaleBias: createColorScaleBias({ greenScale: 0.5, alphaBias: 0.25 }) }),
    )!;
    expect([diagonal[0], diagonal[6], diagonal[18], diagonal[19]]).toEqual([1, 0.5, 1, 0.25]);
  });
});

describe('writeWgpuRenderProxy2DClipMatrix', () => {
  it('maps node-local points to clip space over the open pass viewport', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const { width, height } = getWgpuRenderPassViewport(state);
    const m = writeWgpuRenderProxy2DClipMatrix(state, proxy({}));
    expect([m[0], m[4], m[6], m[7], m[8]]).toEqual([Math.fround(2 / width), Math.fround(-2 / height), -1, 1, 1]);
  });
});
