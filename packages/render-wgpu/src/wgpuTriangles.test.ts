import type { RenderTrianglesLike } from '@flighthq/render/contract';
import { beforeAll, describe, expect, it, vi } from 'vitest';

import type { WgpuRenderPipelineDescriptor } from './types/WgpuRenderPipeline.ts';
import { getWgpuRenderStateRuntime } from './wgpuRenderState.ts';
import { beginWgpuScreenRenderPassForTest, createWgpuRenderStateForTest, installWgpuMock } from './wgpuTestHelper.ts';
import {
  createWgpuTrianglesBuffers,
  disposeWgpuTrianglesBuffers,
  drawWgpuTriangles,
  ensureWgpuTrianglesResources,
} from './wgpuTriangles.ts';

// Identity local space over an 800x600 target: x to clip, y flipped (negative determinant).
const MATRIX = new Float32Array([2 / 800, 0, 0, 0, -2 / 600, 0, -1, 1, 1]);

function square(overrides: Partial<RenderTrianglesLike> = {}): RenderTrianglesLike {
  return {
    colors: null,
    culling: 'none',
    indexCount: 6,
    indices: new Uint32Array([0, 1, 2, 0, 2, 3]),
    positions: new Float32Array([0, 0, 10, 0, 10, 10, 0, 10]),
    uvs: new Float32Array(12),
    vertexCount: 4,
    ...overrides,
  };
}

async function openPass() {
  const state = await createWgpuRenderStateForTest();
  beginWgpuScreenRenderPassForTest(state);
  const pass = getWgpuRenderStateRuntime(state).renderPass!;
  return { pass, state };
}

beforeAll(() => {
  installWgpuMock();
});

describe('createWgpuTrianglesBuffers', () => {
  it('starts with no buffers', () => {
    const buffers = createWgpuTrianglesBuffers();
    expect(buffers.positionBuffer).toBeNull();
    expect(buffers.indexCapacity).toBe(0);
  });
});

describe('disposeWgpuTrianglesBuffers', () => {
  it('retires every buffer and empties the set', async () => {
    const { state } = await openPass();
    const buffers = createWgpuTrianglesBuffers();
    drawWgpuTriangles(state, square(), buffers, null, false, MATRIX, 1, null, null);
    expect(buffers.positionBuffer).not.toBeNull();
    disposeWgpuTrianglesBuffers(state, buffers);
    expect(buffers.positionBuffer).toBeNull();
    expect(buffers.uniformBindGroup).toBeNull();
  });
});

describe('drawWgpuTriangles', () => {
  it('flushes pending draws and issues one 32-bit indexed draw with the white texture', async () => {
    const { pass, state } = await openPass();
    const flush = vi.fn();
    getWgpuRenderStateRuntime(state).flushPendingDraws = flush;
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const setIndexBuffer = vi.spyOn(pass, 'setIndexBuffer');
    const setBindGroup = vi.spyOn(pass, 'setBindGroup');
    const buffers = createWgpuTrianglesBuffers();
    drawWgpuTriangles(state, square(), buffers, null, false, MATRIX, 1, null, null);
    expect(flush).toHaveBeenCalledWith(state);
    expect(drawIndexed).toHaveBeenCalledWith(6);
    expect(setIndexBuffer).toHaveBeenCalledWith(buffers.indexBuffer, 'uint32');
    expect(setBindGroup).toHaveBeenCalledWith(1, ensureWgpuTrianglesResources(state).whiteBindGroup);
  });

  it('binds the color stream only when the list carries colors', async () => {
    const { pass, state } = await openPass();
    const setVertexBuffer = vi.spyOn(pass, 'setVertexBuffer');
    const buffers = createWgpuTrianglesBuffers();
    drawWgpuTriangles(state, square(), buffers, null, false, MATRIX, 1, null, null);
    expect(setVertexBuffer).toHaveBeenCalledWith(2, buffers.uvBuffer);
    expect(buffers.colorBuffer).toBeNull();
    drawWgpuTriangles(
      state,
      square({ colors: new Uint32Array(4).fill(0xff0000ff) }),
      buffers,
      null,
      false,
      MATRIX,
      1,
      null,
      null,
    );
    expect(setVertexBuffer).toHaveBeenLastCalledWith(2, buffers.colorBuffer);
  });

  it('compacts out-of-range triangles and skips work with nothing drawable', async () => {
    const { pass, state } = await openPass();
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const buffers = createWgpuTrianglesBuffers();
    drawWgpuTriangles(
      state,
      square({ indices: new Uint32Array([0, 1, 9, 0, 2, 3]) }),
      buffers,
      null,
      false,
      MATRIX,
      1,
      null,
      null,
    );
    expect(drawIndexed).toHaveBeenCalledWith(3);
    drawIndexed.mockClear();
    drawWgpuTriangles(
      state,
      square({ indices: new Uint32Array([7, 8, 9]), indexCount: 3 }),
      buffers,
      null,
      false,
      MATRIX,
      1,
      null,
      null,
    );
    drawWgpuTriangles(state, square(), buffers, null, false, MATRIX, 0, null, null);
    drawWgpuTriangles(state, square({ indexCount: 2 }), buffers, null, false, MATRIX, 1, null, null);
    expect(drawIndexed).not.toHaveBeenCalled();
  });

  it('bakes culling, blend and format into cached pipelines', async () => {
    const { state } = await openPass();
    const create = vi.spyOn(state.device, 'createRenderPipeline');
    const buffers = createWgpuTrianglesBuffers();
    drawWgpuTriangles(state, square({ culling: 'positive' }), buffers, null, false, MATRIX, 1, null, null);
    drawWgpuTriangles(state, square({ culling: 'positive' }), buffers, null, false, MATRIX, 1, null, null);
    drawWgpuTriangles(state, square({ culling: 'negative' }), buffers, null, false, MATRIX, 1, null, null);
    const descriptors = create.mock.calls.map((call) => call[0] as WgpuRenderPipelineDescriptor);
    expect(descriptors.map((descriptor) => descriptor.primitive?.cullMode)).toEqual(['back', 'front']);
    expect(descriptors[0].primitive?.frontFace).toBe('ccw');
  });

  it('binds a caller texture group', async () => {
    const { pass, state } = await openPass();
    const setBindGroup = vi.spyOn(pass, 'setBindGroup');
    const group = ensureWgpuTrianglesResources(state).whiteBindGroup;
    const custom = { ...group };
    drawWgpuTriangles(state, square(), createWgpuTrianglesBuffers(), custom, true, MATRIX, 1, null, null);
    expect(setBindGroup).toHaveBeenCalledWith(1, custom);
  });
});

describe('ensureWgpuTrianglesResources', () => {
  it('creates the device resources once', async () => {
    const state = await createWgpuRenderStateForTest();
    const resources = ensureWgpuTrianglesResources(state);
    expect(ensureWgpuTrianglesResources(state)).toBe(resources);
    expect(resources.pipelines.size).toBe(0);
  });
});
