import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
} from '@flighthq/render-wgpu/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';
import { beforeAll, describe, expect, it, vi } from 'vitest';

import { registerWgpuCustomBatchShader } from './wgpuCustomShaderBatch.ts';
import {
  createWgpuCustomShaderTriangleBatchData,
  destroyWgpuCustomShaderTriangleBatchData,
  drawWgpuCustomShaderTriangleBatch,
  wgpuCustomShaderTriangleBatchRenderer,
} from './wgpuCustomShaderTriangleBatch.ts';

const FRAGMENT = 'fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }';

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
    rendererData: createWgpuCustomShaderTriangleBatchData({} as never, source),
    source,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

async function openPass() {
  const state = await createWgpuRenderStateForTest();
  beginWgpuScreenRenderPassForTest(state);
  return { pass: getWgpuRenderStateRuntime(state).renderPass!, state };
}

beforeAll(() => {
  installWgpuMock();
});

describe('createWgpuCustomShaderTriangleBatchData', () => {
  it('starts both buffer sets empty', () => {
    const data = createWgpuCustomShaderTriangleBatchData({} as never, square()) as unknown as {
      custom: { buffers: Map<string, unknown> };
      stock: { positionBuffer: unknown };
    };
    expect([data.custom.buffers.size, data.stock.positionBuffer]).toEqual([0, null]);
  });
});

describe('destroyWgpuCustomShaderTriangleBatchData', () => {
  it('retires the buffers of both draws', async () => {
    const { state } = await openPass();
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    const node = proxy(square(), createCustomShaderMaterial({ shaderKey: 'k' }));
    drawWgpuCustomShaderTriangleBatch(state, node);
    const data = node.rendererData as unknown as { custom: { buffers: Map<string, unknown> } };
    expect(data.custom.buffers.size).toBeGreaterThan(0);
    destroyWgpuCustomShaderTriangleBatchData(state, node.rendererData!);
    expect(data.custom.buffers.size).toBe(0);
  });
});

describe('drawWgpuCustomShaderTriangleBatch', () => {
  it('draws a batch without a custom material through the stock draw, on its own buffers', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const node = proxy(square(), null);
    const data = node.rendererData;
    drawWgpuCustomShaderTriangleBatch(state, node);
    expect(drawIndexed).toHaveBeenCalledWith(6);
    expect(node.rendererData).toBe(data);
  });

  it('draws a custom-shaded batch through its key with its streams', async () => {
    const { pass, state } = await openPass();
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const batch = square();
    batch.data.attributes = { wave: { components: 1, values: new Float32Array(4) } };
    drawWgpuCustomShaderTriangleBatch(state, proxy(batch, createCustomShaderMaterial({ shaderKey: 'k' })));
    expect(drawIndexed).toHaveBeenCalledWith(6);
  });

  it('draws nothing, rather than the standard material, when the key has no batch source', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    drawWgpuCustomShaderTriangleBatch(state, proxy(square(), createCustomShaderMaterial({ shaderKey: 'absent' })));
    expect(drawIndexed).not.toHaveBeenCalled();
  });
});

describe('wgpuCustomShaderTriangleBatchRenderer', () => {
  it('submits through drawWgpuCustomShaderTriangleBatch', () => {
    expect(wgpuCustomShaderTriangleBatchRenderer.submit).toBe(drawWgpuCustomShaderTriangleBatch);
    expect(wgpuCustomShaderTriangleBatchRenderer.createData).toBe(createWgpuCustomShaderTriangleBatchData);
  });
});
