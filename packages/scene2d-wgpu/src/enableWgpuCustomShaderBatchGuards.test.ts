import { createLogState } from '@flighthq/log/contract';
import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  installWgpuMock,
} from '@flighthq/render-wgpu/contract';
import { createTriangleBatch, resizeTriangleBatch } from '@flighthq/trianglebatch/contract';
import { beforeAll, describe, expect, it } from 'vitest';

import {
  areWgpuCustomShaderBatchGuardsEnabled,
  enableWgpuCustomShaderBatchGuards,
} from './enableWgpuCustomShaderBatchGuards.ts';
import { createWgpuCustomShaderBatchBuffers, drawWgpuCustomShaderTriangles } from './wgpuCustomShaderBatch.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('areWgpuCustomShaderBatchGuardsEnabled', () => {
  it('reports whether the guard is installed', async () => {
    const state = await createWgpuRenderStateForTest();
    expect(areWgpuCustomShaderBatchGuardsEnabled(state)).toBe(false);
    enableWgpuCustomShaderBatchGuards(state, null);
    expect(areWgpuCustomShaderBatchGuardsEnabled(state)).toBe(true);
  });
});

describe('enableWgpuCustomShaderBatchGuards', () => {
  it('warns once per key and reason when a custom-shaded batch draws nothing', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const log = createLogState();
    enableWgpuCustomShaderBatchGuards(state, log);
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 3, 3);
    const material = createCustomShaderMaterial({ shaderKey: 'absent' });
    const matrix = new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]);
    const buffers = createWgpuCustomShaderBatchBuffers();
    for (let i = 0; i < 2; i++) {
      drawWgpuCustomShaderTriangles(state, batch.data, null, material, buffers, null, false, matrix, 1, null, null);
    }
    expect([...log.onceKeys]).toEqual(['scene2d-wgpu:custom-shader-batch:absent:missing-source']);
  });
});
