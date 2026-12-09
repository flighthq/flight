import { createColorScaleBias } from '@flighthq/materials/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { describe, expect, it } from 'vitest';

import { getGlRenderProxy2DColorMatrix, writeGlRenderProxy2DClipMatrix } from './glRenderProxy2DDraw.ts';
import { createGlState } from './glTestHelper.ts';

function proxy(overrides: Partial<RenderProxy2D>): RenderProxy2D {
  return {
    colorMatrix: null,
    colorScaleBias: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    ...overrides,
  } as unknown as RenderProxy2D;
}

describe('getGlRenderProxy2DColorMatrix', () => {
  it('returns the full matrix, the scale/bias diagonal, or null', () => {
    const full = new Float32Array(20).fill(2);
    expect(getGlRenderProxy2DColorMatrix(proxy({ colorMatrix: full }))).toBe(full);
    expect(getGlRenderProxy2DColorMatrix(proxy({}))).toBeNull();
    const diagonal = getGlRenderProxy2DColorMatrix(
      proxy({
        colorScaleBias: createColorScaleBias({
          greenScale: 0.5,
          alphaBias: 0.25,
        }),
      }),
    )!;
    expect([diagonal[0], diagonal[6], diagonal[18], diagonal[19]]).toEqual([1, 0.5, 1, 0.25]);
  });
});

describe('writeGlRenderProxy2DClipMatrix', () => {
  it('maps node-local points to clip space over the render-target viewport', () => {
    const { state } = createGlState();
    getGlRenderStateRuntime(state).renderTargetViewport = {
      height: 128,
      width: 256,
      x: 0,
      y: 0,
    } as never;
    const m = writeGlRenderProxy2DClipMatrix(
      state,
      proxy({
        transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 128, ty: 64 } as never,
      }),
    );
    // (0, 0) local lands at the viewport center: x = 128 * 2/256 - 1 = 0, y = -(64 * 2/128) + 1 = 0.
    expect([m[0], m[4], m[6], m[7], m[8]]).toEqual([2 / 256, -2 / 128, 0, 0, 1]);
  });
});
