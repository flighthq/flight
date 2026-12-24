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
import {
  beginWgpuScreenRenderPassForTest,
  createReadyImageElementForTest,
  createWgpuRenderStateForTest,
  ensureWgpuTrianglesResources,
  getWgpuRenderStateRuntime,
  installWgpuMock,
  registerWgpuImageTextureResolver,
} from '@flighthq/render-wgpu/contract';
import type { WgpuTrianglesBuffers } from '@flighthq/render-wgpu/contract';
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
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import {
  createWgpuTriangleBatchData,
  destroyWgpuTriangleBatchData,
  drawWgpuTriangleBatch,
  wgpuTriangleBatchRenderer,
} from './wgpuTriangleBatch.ts';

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

async function openPass() {
  const state = await createWgpuRenderStateForTest();
  beginWgpuScreenRenderPassForTest(state);
  return { pass: getWgpuRenderStateRuntime(state).renderPass!, state };
}

function proxy(source: TriangleBatch, overrides: Partial<RenderProxy2D> = {}): RenderProxy2D {
  return {
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
    rendererData: createWgpuTriangleBatchData({} as never, source),
    source,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    ...overrides,
  } as unknown as RenderProxy2D;
}

beforeAll(() => {
  installWgpuMock();
});

describe('createWgpuTriangleBatchData', () => {
  it('starts an empty buffer set', () => {
    const data = createWgpuTriangleBatchData({} as never, square()) as unknown as WgpuTrianglesBuffers;
    expect(data.positionBuffer).toBeNull();
  });
});

describe('destroyWgpuTriangleBatchData', () => {
  it('retires the buffers the node drew with', async () => {
    const { state } = await openPass();
    const node = proxy(square());
    drawWgpuTriangleBatch(state, node);
    const buffers = node.rendererData as unknown as WgpuTrianglesBuffers;
    expect(buffers.indexBuffer).not.toBeNull();
    destroyWgpuTriangleBatchData(state, node.rendererData!);
    expect(buffers.indexBuffer).toBeNull();
  });
});

describe('drawWgpuTriangleBatch', () => {
  it('flushes pending quads and draws once with the white texture', async () => {
    const { pass, state } = await openPass();
    const flush = vi.fn();
    getWgpuRenderStateRuntime(state).flushPendingDraws = flush;
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const setBindGroup = vi.spyOn(pass, 'setBindGroup');
    drawWgpuTriangleBatch(state, proxy(square()));
    expect(flush).toHaveBeenCalled();
    expect(drawIndexed).toHaveBeenCalledWith(6);
    expect(setBindGroup).toHaveBeenCalledWith(1, ensureWgpuTrianglesResources(state).whiteBindGroup);
  });

  it('draws nothing for an empty batch, missing data or a texture without a source', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    drawWgpuTriangleBatch(state, proxy(createTriangleBatch()));
    drawWgpuTriangleBatch(state, proxy(square(), { rendererData: null }));
    const textured = square();
    textured.data.texture = createTexture();
    drawWgpuTriangleBatch(state, proxy(textured));
    expect(drawIndexed).not.toHaveBeenCalled();
  });

  it('draws nothing for a CustomShaderMaterial and reports the miss, rather than stock shading', async () => {
    const { pass, state } = await openPass();
    enableRenderRegistriesGuards(state, null);
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const material = createCustomShaderMaterial({ shaderKey: 'k' });
    drawWgpuTriangleBatch(state, proxy(square(), { material }));
    expect(drawIndexed).not.toHaveBeenCalled();
    expect(explainRenderRegistriesMisses(state).misses).toEqual([
      { kind: CustomShaderMaterialKind, registry: RenderRegistryTable.MaterialRenderer },
    ]);
  });

  it('binds a resolved texture with its own sampler', async () => {
    const { pass, state } = await openPass();
    registerWgpuImageTextureResolver(state);
    const setBindGroup = vi.spyOn(pass, 'setBindGroup');
    const image = createImageResource(createReadyImageElementForTest(4, 4));
    image.width = 4;
    image.height = 4;
    const batch = square();
    batch.data.texture = createTexture({ dimension: '2d', source: image });
    drawWgpuTriangleBatch(state, proxy(batch));
    const textureGroups = setBindGroup.mock.calls.filter((call) => call[0] === 1).map((call) => call[1]);
    expect(textureGroups).toHaveLength(1);
    expect(textureGroups[0]).not.toBe(ensureWgpuTrianglesResources(state).whiteBindGroup);
  });

  it('accepts a color scale/bias', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    drawWgpuTriangleBatch(state, proxy(square(), { colorScaleBias: createColorScaleBias({ redScale: 0.5 }) }));
    expect(drawIndexed).toHaveBeenCalledWith(6);
  });
});

describe('wgpuTriangleBatchRenderer', () => {
  it('owns per-node buffers and submits through drawWgpuTriangleBatch', () => {
    expect(wgpuTriangleBatchRenderer.submit).toBe(drawWgpuTriangleBatch);
    expect(wgpuTriangleBatchRenderer.createData).toBe(createWgpuTriangleBatchData);
    expect(typeof wgpuTriangleBatchRenderer.destroyData).toBe('function');
  });
});
