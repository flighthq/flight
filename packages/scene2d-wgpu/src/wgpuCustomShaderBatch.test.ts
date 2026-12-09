import { createCustomShaderMaterial } from '@flighthq/materials/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
} from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatchData } from '@flighthq/trianglebatch/contract';
import { beforeAll, describe, expect, it, vi } from 'vitest';

import {
  composeWgpuCustomBatchShaderSource,
  createWgpuCustomShaderBatchBuffers,
  disposeWgpuCustomShaderBatchBuffers,
  drawWgpuCustomShaderTriangles,
  explainWgpuCustomShaderBatch,
  registerWgpuCustomBatchShader,
} from './wgpuCustomShaderBatch.ts';

const FRAGMENT = 'fn flightCustomFragment(color : vec4f, v : FlightVertex) -> vec4f { return color; }';
const IDENTITY = new Float32Array([1, 0, 0, 0, 1, 0, 0, 0, 1]);

function square(): TriangleBatchData {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 4, 6);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3]);
  return batch.data;
}

async function openPass() {
  const state = await createWgpuRenderStateForTest();
  beginWgpuScreenRenderPassForTest(state);
  return { pass: getWgpuRenderStateRuntime(state).renderPass!, state };
}

function draw(
  state: WgpuRenderState,
  shaderKey: string,
  attributes: Record<string, ShaderAttribute> | null = null,
  uniforms: Record<string, number | number[]> | null = null,
) {
  const buffers = createWgpuCustomShaderBatchBuffers();
  const material = createCustomShaderMaterial({ shaderKey, uniforms });
  drawWgpuCustomShaderTriangles(state, square(), attributes, material, buffers, null, false, IDENTITY, 1, null, null);
  return buffers;
}

beforeAll(() => {
  installWgpuMock();
});

describe('composeWgpuCustomBatchShaderSource', () => {
  it('sets the clip position from the geometry after the vertex hook, so the hook cannot move a vertex', () => {
    const code = composeWgpuCustomBatchShaderSource(
      { fragment: FRAGMENT, vertex: 'fn flightCustomVertex(v : FlightVertex) -> FlightVertex { return v; }' },
      [['wave', 2]],
      ['time'],
      ['mask'],
    );
    expect(code).toContain('@location(3) attribute_wave : vec2f,');
    expect(code).toContain('@location(2) wave : vec2f,');
    expect(code).toContain('  time : vec4f,');
    expect(code).toContain('fn flightSampleTexture_mask(uv : vec2f) -> vec4f {');
    expect(code).toContain('@group(2) @binding(0) var flightTexture_mask : texture_2d<f32>;');
    const hook = code.indexOf('  v = flightCustomVertex(v);');
    expect(hook).toBeGreaterThan(0);
    expect(code.indexOf('  v.position = vec4f(clip.xy, 0.0, 1.0);')).toBeGreaterThan(hook);
  });

  it('omits the vertex hook call without vertex source and keeps a placeholder uniform block', () => {
    const code = composeWgpuCustomBatchShaderSource({ fragment: FRAGMENT }, [], [], []);
    expect(code).not.toContain('flightCustomVertex');
    expect(code).toContain('  flightUnused : vec4f,');
  });
});

describe('createWgpuCustomShaderBatchBuffers', () => {
  it('starts empty', () => {
    const buffers = createWgpuCustomShaderBatchBuffers();
    expect([buffers.buffers.size, buffers.uniformBindGroup]).toEqual([0, null]);
  });
});

describe('disposeWgpuCustomShaderBatchBuffers', () => {
  it('retires every buffer the batch drew with', async () => {
    const { state } = await openPass();
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    const buffers = draw(state, 'k');
    expect(buffers.buffers.size).toBeGreaterThan(0);
    disposeWgpuCustomShaderBatchBuffers(state, buffers);
    expect([buffers.buffers.size, buffers.uniformBindGroup]).toEqual([0, null]);
  });
});

describe('drawWgpuCustomShaderTriangles', () => {
  it('draws once with each stream in a vertex buffer after the stock three', async () => {
    const { pass, state } = await openPass();
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    const setVertexBuffer = vi.spyOn(pass, 'setVertexBuffer');
    draw(state, 'k', { wave: { components: 2, values: new Float32Array(8) } }, { time: 1, tint: [1, 0, 0] });
    expect(drawIndexed).toHaveBeenCalledWith(6);
    expect(setVertexBuffer.mock.calls.map((call) => call[0])).toEqual([0, 1, 2, 3]);
  });

  it('draws nothing and reports through the guard when the key has no batch source', async () => {
    const { pass, state } = await openPass();
    const guard = vi.fn();
    getWgpuRenderStateRuntime(state).registries.customBatchShaderGuard = guard;
    const drawIndexed = vi.spyOn(pass, 'drawIndexed');
    draw(state, 'absent');
    expect(drawIndexed).not.toHaveBeenCalled();
    expect(guard).toHaveBeenCalledWith('absent', 'missing-source');
  });

  it('builds the module once per key and layout', async () => {
    const { state } = await openPass();
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    const createShaderModule = vi.spyOn(state.device, 'createShaderModule');
    draw(state, 'k');
    draw(state, 'k');
    expect(createShaderModule).toHaveBeenCalledTimes(1);
  });
});

describe('explainWgpuCustomShaderBatch', () => {
  it('names the first blocking reason as plain data', async () => {
    const { state } = await openPass();
    const material = createCustomShaderMaterial({ shaderKey: 'k' });
    expect(explainWgpuCustomShaderBatch(state, material, null, 3).status).toBe('missing-source');
    registerWgpuCustomBatchShader(state, 'k', { fragment: FRAGMENT });
    expect(explainWgpuCustomShaderBatch(state, material, null, 3).status).toBe('ready');
    const many: Record<string, ShaderAttribute> = {};
    for (let i = 0; i < 6; i++) many[`s${i}`] = { components: 1, values: new Float32Array(3) };
    expect(explainWgpuCustomShaderBatch(state, material, many, 3).status).toBe('too-many-attributes');
    const wide = createCustomShaderMaterial({ shaderKey: 'k', uniforms: { big: [1, 2, 3, 4, 5] } });
    expect(explainWgpuCustomShaderBatch(state, wide, null, 3).status).toBe('invalid-uniform');
    expect(explainWgpuCustomShaderBatch(state, createCustomShaderMaterial(), null, 3).status).toBe('empty-key');
  });
});

describe('registerWgpuCustomBatchShader', () => {
  it('creates the batch source table on first registration only', async () => {
    const { state } = await openPass();
    const registries = getWgpuRenderStateRuntime(state).registries;
    expect(registries.customBatchShaders ?? null).toBeNull();
    registerWgpuCustomBatchShader(state, 'a', { fragment: FRAGMENT });
    expect([...registries.customBatchShaders!.keys()]).toEqual(['a']);
  });
});
