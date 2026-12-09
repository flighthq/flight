import { createLogState } from '@flighthq/log/contract';
import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import { createTriangleBatch, resizeTriangleBatch } from '@flighthq/trianglebatch/contract';
import { describe, expect, it } from 'vitest';

import {
  areGlCustomShaderBatchGuardsEnabled,
  enableGlCustomShaderBatchGuards,
} from './enableGlCustomShaderBatchGuards.ts';
import { drawGlCustomShaderTriangles } from './glCustomShaderBatch.ts';
import { createGlState } from './glTestHelper.ts';

describe('areGlCustomShaderBatchGuardsEnabled', () => {
  it('reports whether the guard is installed', () => {
    const { state } = createGlState();
    expect(areGlCustomShaderBatchGuardsEnabled(state)).toBe(false);
    enableGlCustomShaderBatchGuards(state, null);
    expect(areGlCustomShaderBatchGuardsEnabled(state)).toBe(true);
  });
});

describe('enableGlCustomShaderBatchGuards', () => {
  it('warns once per key and reason when a custom-shaded batch draws nothing', () => {
    const { state } = createGlState();
    const log = createLogState();
    enableGlCustomShaderBatchGuards(state, log);
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 3, 3);
    const material = createCustomShaderMaterial({ shaderKey: 'absent' });
    const matrix = new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]);
    drawGlCustomShaderTriangles(state, batch.data, null, material, null, matrix, 1, null);
    drawGlCustomShaderTriangles(state, batch.data, null, material, null, matrix, 1, null);
    expect([...log.onceKeys]).toEqual(['scene2d-gl:custom-shader-batch:absent:missing-source']);
  });
});
