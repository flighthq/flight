import { createCustomShaderMaterial, createStandardMaterial } from '@flighthq/materials/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';
import { describe, expect, it, vi } from 'vitest';

import { registerGlCustomBatchShader } from './glCustomShaderBatch.ts';
import { drawGlCustomShaderTriangleBatch, glCustomShaderTriangleBatchRenderer } from './glCustomShaderTriangleBatch.ts';
import { createGlState } from './glTestHelper.ts';

function square(): TriangleBatch {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3]);
  return batch;
}

function proxy(source: TriangleBatch, material: RenderProxy2D['material']): RenderProxy2D {
  return {
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
    material,
    source,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

describe('drawGlCustomShaderTriangleBatch', () => {
  it('draws a batch without a custom material exactly as the stock renderer', () => {
    const { state, gl } = createGlState();
    drawGlCustomShaderTriangleBatch(state, proxy(square(), null));
    drawGlCustomShaderTriangleBatch(state, proxy(square(), createStandardMaterial()));
    expect(gl.drawElements).toHaveBeenCalledTimes(2);
  });

  it('draws a custom-shaded batch through its key, with its attribute streams', () => {
    const { state, gl } = createGlState();
    registerGlCustomBatchShader(state, 'glow', {
      fragment: 'vec4 flightCustomFragment(vec4 c) { return c; }',
    });
    const batch = square();
    batch.data.attributes = {
      glow: { components: 1, values: new Float32Array([0, 1, 1, 0]) },
    };
    drawGlCustomShaderTriangleBatch(state, proxy(batch, createCustomShaderMaterial({ shaderKey: 'glow' })));
    expect(gl.drawElements).toHaveBeenCalledTimes(1);
    expect(gl.vertexAttribPointer).toHaveBeenCalledWith(3, 1, gl.FLOAT, false, 0, 0);
  });

  it('draws nothing, rather than the standard material, when the key has no batch source', () => {
    const { state, gl } = createGlState();
    const applyBlendMode = vi.fn();
    state.applyBlendMode = applyBlendMode;
    drawGlCustomShaderTriangleBatch(state, proxy(square(), createCustomShaderMaterial({ shaderKey: 'absent' })));
    expect(gl.drawElements).not.toHaveBeenCalled();
  });
});

describe('glCustomShaderTriangleBatchRenderer', () => {
  it('submits through drawGlCustomShaderTriangleBatch and keeps no per-node data', () => {
    expect(glCustomShaderTriangleBatchRenderer.submit).toBe(drawGlCustomShaderTriangleBatch);
    expect(glCustomShaderTriangleBatchRenderer.createData({} as never, square())).toBeNull();
  });
});
