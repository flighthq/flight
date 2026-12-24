import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import {
  CustomShaderMaterialKind,
  createColorScaleBias,
  createCustomShaderMaterial,
} from '@flighthq/materials/contract';
import { getGlRenderStateRuntime, registerGlImageTextureResolver } from '@flighthq/render-gl/contract';
import {
  RenderRegistryTable,
  enableRenderRegistriesGuards,
  explainRenderRegistriesMisses,
} from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createTexture } from '@flighthq/texture/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import { createGlState } from './glTestHelper.ts';
import { drawGlTriangleBatch, glTriangleBatchRenderer } from './glTriangleBatch.ts';

// The resolver slot is shared by every test file in the process, so this file declares and clears its own.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

function square(): TriangleBatch {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3]);
  return batch;
}

function proxy(source: TriangleBatch, overrides: Partial<RenderProxy2D> = {}): RenderProxy2D {
  return {
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
    source,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    ...overrides,
  } as unknown as RenderProxy2D;
}

describe('drawGlTriangleBatch', () => {
  it('flushes pending quads, applies the blend mode and draws once', () => {
    const { state, gl } = createGlState();
    const flush = vi.fn();
    getGlRenderStateRuntime(state).flushPendingDraws = flush;
    const applyBlendMode = vi.fn();
    state.applyBlendMode = applyBlendMode;
    drawGlTriangleBatch(state, proxy(square(), { blendMode: 'add' as never }));
    expect(flush).toHaveBeenCalled();
    expect(applyBlendMode).toHaveBeenCalledWith(state, 'add');
    expect(gl.drawElements).toHaveBeenCalledWith(gl.TRIANGLES, 6, gl.UNSIGNED_INT, 0);
  });

  it('draws nothing for an empty batch or a texture without a source', () => {
    const { state, gl } = createGlState();
    drawGlTriangleBatch(state, proxy(createTriangleBatch()));
    const textured = square();
    textured.data.texture = createTexture();
    drawGlTriangleBatch(state, proxy(textured));
    expect(gl.drawElements).not.toHaveBeenCalled();
  });

  it('draws nothing for a CustomShaderMaterial and reports the miss, rather than stock shading', () => {
    const { state, gl } = createGlState();
    enableRenderRegistriesGuards(state, null);
    const flush = vi.fn();
    getGlRenderStateRuntime(state).flushPendingDraws = flush;
    const material = createCustomShaderMaterial({ shaderKey: 'k' });
    drawGlTriangleBatch(state, proxy(square(), { material }));
    expect(gl.drawElements).not.toHaveBeenCalled();
    expect(flush).not.toHaveBeenCalled();
    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: CustomShaderMaterialKind, registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('samples a resolved texture', () => {
    const { state, gl } = createGlState();
    registerGlImageTextureResolver(state);
    const image = createImageResource(document.createElement('img'));
    image.width = 4;
    image.height = 4;
    const batch = square();
    batch.data.texture = createTexture({ dimension: '2d', source: image });
    drawGlTriangleBatch(state, proxy(batch));
    const resources = getGlRenderStateRuntime(state).context.trianglesResources!;
    expect(gl.uniform1i).toHaveBeenCalledWith(resources.locTextured, 1);
    expect(gl.drawElements).toHaveBeenCalledTimes(1);
  });

  it('folds a color scale/bias into the diagonal color matrix', () => {
    const { state, gl } = createGlState();
    const scaleBias = createColorScaleBias({ alphaBias: 0.25, redScale: 0.5 });
    drawGlTriangleBatch(state, proxy(square(), { colorScaleBias: scaleBias }));
    const resources = getGlRenderStateRuntime(state).context.trianglesResources!;
    expect(gl.uniform1i).toHaveBeenCalledWith(resources.locColorMatrixEnabled, 1);
    expect(gl.uniform4f).toHaveBeenCalledWith(resources.locColorRows[0], 0.5, 0, 0, 0);
    expect(gl.uniform4f).toHaveBeenCalledWith(resources.locColorBias, 0, 0, 0, 0.25);
  });
});

describe('glTriangleBatchRenderer', () => {
  it('submits through drawGlTriangleBatch and keeps no per-node data', () => {
    expect(glTriangleBatchRenderer.submit).toBe(drawGlTriangleBatch);
    expect(glTriangleBatchRenderer.createData({} as never, square())).toBeNull();
  });
});
