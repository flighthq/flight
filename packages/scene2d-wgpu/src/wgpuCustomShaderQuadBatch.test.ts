import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createReadyImageElementForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
  registerWgpuImageTextureResolver,
} from '@flighthq/render-wgpu/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createTexture } from '@flighthq/texture/contract';
import { TextureAtlasRotation } from '@flighthq/textureatlas/contract';
import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';

import { registerWgpuCustomBatchShader } from './wgpuCustomShaderBatch.ts';
import {
  createWgpuCustomShaderQuadBatchData,
  destroyWgpuCustomShaderQuadBatchData,
  drawWgpuCustomShaderQuadBatch,
  wgpuCustomShaderQuadBatchRenderer,
} from './wgpuCustomShaderQuadBatch.ts';
import { wgpuQuadBatchRenderer } from './wgpuQuadBatch.ts';

// The resolver slot is shared by every test file in the process, so this file declares and clears its own.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

const FRAGMENT = 'fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }';

function proxy(material: RenderProxy2D['material'], attributes: unknown = null): RenderProxy2D {
  const image = createImageResource(createReadyImageElementForTest(64, 64));
  image.width = 64;
  image.height = 64;
  return {
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
    material,
    rendererData: createWgpuCustomShaderQuadBatchData({} as never, {} as never),
    source: {
      data: {
        atlas: {
          regions: [{ rotation: TextureAtlasRotation.None, x: 0, y: 0, width: 32, height: 16 }],
          texture: createTexture({ dimension: '2d', source: image }),
        },
        attributes,
        ids: new Uint16Array([0, 0]),
        instanceCount: 2,
        transforms: new Float32Array([0, 0, 100, 0]),
        transformType: 'vector2',
      },
    },
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
}

async function openPass() {
  const state = await createWgpuRenderStateForTest();
  registerWgpuImageTextureResolver(state);
  registerWgpuCustomBatchShader(state, 'quad', { fragment: FRAGMENT });
  beginWgpuScreenRenderPassForTest(state);
  return { pass: getWgpuRenderStateRuntime(state).renderPass!, state };
}

beforeAll(() => {
  installWgpuMock();
});

describe('createWgpuCustomShaderQuadBatchData', () => {
  it('starts an empty buffer set', () => {
    const data = createWgpuCustomShaderQuadBatchData({} as never, {} as never) as unknown as {
      buffers: Map<string, unknown>;
    };
    expect(data.buffers.size).toBe(0);
  });
});

describe('destroyWgpuCustomShaderQuadBatchData', () => {
  it('retires the buffers the batch drew with', async () => {
    const { state } = await openPass();
    const node = proxy(createCustomShaderMaterial({ shaderKey: 'quad' }));
    drawWgpuCustomShaderQuadBatch(state, node);
    const data = node.rendererData as unknown as { buffers: Map<string, unknown> };
    expect(data.buffers.size).toBeGreaterThan(0);
    destroyWgpuCustomShaderQuadBatchData(state, node.rendererData!);
    expect(data.buffers.size).toBe(0);
  });
});

describe('drawWgpuCustomShaderQuadBatch', () => {
  it('draws the expanded quads in one call with a per-quad stream', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const setVertexBuffer = vi.spyOn(pass, 'setVertexBuffer');
    const attributes = { glow: { components: 1, values: new Float32Array([0.25, 0.75]) } };
    drawWgpuCustomShaderQuadBatch(state, proxy(createCustomShaderMaterial({ shaderKey: 'quad' }), attributes));
    expect(drawIndexed).toHaveBeenCalledWith(12);
    expect(setVertexBuffer.mock.calls.map((call) => call[0])).toEqual([0, 1, 2, 3]);
  });

  it('draws a batch without a custom material through the stock quad renderer', async () => {
    const { state } = await openPass();
    const submit = vi.spyOn(wgpuQuadBatchRenderer, 'submit').mockImplementation(() => {});
    const node = proxy(null);
    drawWgpuCustomShaderQuadBatch(state, node);
    expect(submit).toHaveBeenCalledWith(state, node);
    submit.mockRestore();
  });
});

describe('wgpuCustomShaderQuadBatchRenderer', () => {
  it('submits through drawWgpuCustomShaderQuadBatch in the quad format', () => {
    expect(wgpuCustomShaderQuadBatchRenderer.submit).toBe(drawWgpuCustomShaderQuadBatch);
    expect(wgpuCustomShaderQuadBatchRenderer.format).toBe(wgpuQuadBatchRenderer.format);
  });
});
