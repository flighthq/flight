import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { CustomShaderMaterialKind, createCustomShaderMaterial } from '@flighthq/materials/contract';
import { createQuadBatch, reserveQuadBatch, QuadBatchKind } from '@flighthq/quadbatch/contract';
import type { WgpuDevice, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import {
  beginWgpuScreenRenderPassForTest,
  getWgpuRenderStateRuntime,
  registerWgpuRenderTextureResolver,
  renderIntoWgpuRenderTexture,
  submitWgpuFrame,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';
import {
  RenderRegistryTable,
  enableRenderRegistriesGuards,
  explainRenderRegistriesMisses,
  getOrCreateRenderProxy2D,
  getRenderProxy2D,
  prepareScene2DRender,
  getRenderStateRuntime,
  registerNodeRenderer,
} from '@flighthq/render/contract';
import { createRenderTexture } from '@flighthq/texture/contract';
import { createTextureAtlas, createTextureAtlasRegion } from '@flighthq/textureatlas/contract';
import { TextureAtlasRotation } from '@flighthq/textureatlas/contract';
import { describe, expect, it } from 'vitest';

import { wgpuQuadBatchRenderer, ensureWgpuQuadBatchResources, getWgpuQuadBatchPipeline } from './wgpuQuadBatch.ts';
import { flushWgpuQuadBatchWriter } from './wgpuQuadBatchWriter.ts';
import { registerWgpuStandardMaterial } from './wgpuStandardMaterial.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('ensureWgpuQuadBatchResources', () => {
  it('returns resources with bind group layouts and a pipelines WeakMap', async () => {
    const state = await createWgpuRenderStateForTest();
    const resources = ensureWgpuQuadBatchResources(state);
    expect(resources.instanceBindGroupLayout).toBeDefined();
    expect(resources.materialBindGroupLayout).toBeDefined();
    expect(resources.basePipelineLayout).toBeDefined();
    expect(resources.materialPipelineLayout).toBeDefined();
    expect(resources.pipelines).toBeInstanceOf(WeakMap);
  });

  it('is idempotent — returns the same resources on repeated calls', async () => {
    const state = await createWgpuRenderStateForTest();
    const r1 = ensureWgpuQuadBatchResources(state);
    const r2 = ensureWgpuQuadBatchResources(state);
    expect(r1).toBe(r2);
  });
});

describe('getWgpuQuadBatchPipeline', () => {
  it('creates and caches a pipeline for a given shader module', async () => {
    const state = await createWgpuRenderStateForTest();
    const resources = ensureWgpuQuadBatchResources(state);
    const module = state.device.createShaderModule({ code: '' });
    const pipeline = getWgpuQuadBatchPipeline(state, resources, module, false, null);
    expect(pipeline).toBeDefined();
    const pipeline2 = getWgpuQuadBatchPipeline(state, resources, module, false, null);
    expect(pipeline2).toBe(pipeline);
  });
});

describe('wgpuQuadBatchRenderer', () => {
  it('registers wgpuQuadBatchRenderer under QuadBatchKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, QuadBatchKind, wgpuQuadBatchRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(QuadBatchKind)).toBe(wgpuQuadBatchRenderer);
  });

  it('has a createData function', () => {
    expect(typeof wgpuQuadBatchRenderer.createData).toBe('function');
  });

  it('has a submit function', () => {
    expect(typeof wgpuQuadBatchRenderer.submit).toBe('function');
  });
});

describe('wgpuQuadBatchRenderer.submit', () => {
  it('does not throw when atlas is null', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);

    const batch = createQuadBatch();
    prepareScene2DRender(state, batch);
    const renderProxy = getRenderProxy2D(state, batch)!;

    expect(() => {
      wgpuQuadBatchRenderer.submit(state, renderProxy);
      flushWgpuQuadBatchWriter(state as any);
    }).not.toThrow();
    submitWgpuFrame(state);
  });

  it('draws nothing for a CustomShaderMaterial, even with a 3D renderer under its kind', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuRenderTextureResolver(state);
    registerWgpuStandardMaterial(state);
    enableRenderRegistriesGuards(state, null);
    const runtime = getWgpuRenderStateRuntime(state);
    const texture = createRenderTexture({ height: 64, width: 64 });
    renderIntoWgpuRenderTexture(state, texture, () => {}, { color: [0, 0, 0, 0], depth: 1.0, stencil: 0 });
    const batch = createQuadBatch();
    batch.data.atlas = createTextureAtlas({
      regions: [createTextureAtlasRegion({ height: 16, id: 0, width: 16, x: 0, y: 0 })],
      texture,
    });
    reserveQuadBatch(batch, 1);
    batch.data.instanceCount = 1;
    batch.data.ids[0] = 0;
    batch.material = createCustomShaderMaterial({ shaderKey: 'k' });
    prepareScene2DRender(state, batch);

    // With only the standard renderer registered, it does not stand in for the custom program.
    wgpuQuadBatchRenderer.submit(state, getOrCreateRenderProxy2D(state, batch));
    expect(runtime.quadBatchWriterCount).toBe(0);
    // The 3D CustomShaderMaterial renderer shares the material table; the stock batch must not call
    // it as a quad renderer either.
    runtime.registries.materialRenderers = new Map([
      ...runtime.registries.materialRenderers,
      [CustomShaderMaterialKind, { bind() {}, draw() {} }],
    ]);
    expect(() => wgpuQuadBatchRenderer.submit(state, getOrCreateRenderProxy2D(state, batch))).not.toThrow();
    expect(runtime.quadBatchWriterCount).toBe(0);
    expect(explainRenderRegistriesMisses(state).misses).toContainEqual({
      kind: CustomShaderMaterialKind,
      registry: RenderRegistryTable.MaterialRenderer,
    });
    submitWgpuFrame(state);
  });

  it('packs a rotated region with upright geometry and affine UV axes', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuRenderTextureResolver(state);
    registerWgpuStandardMaterial(state);
    const texture = createRenderTexture({ height: 64, width: 64 });
    renderIntoWgpuRenderTexture(state, texture, () => {}, { color: [0, 0, 0, 0], depth: 1.0, stencil: 0 });
    const batch = ((created) => {
      Object.assign(created.data, {
        atlas: createTextureAtlas({
          regions: [
            createTextureAtlasRegion({
              height: 40,
              id: 0,
              rotation: TextureAtlasRotation.Clockwise90,
              width: 20,
              x: 0,
              y: 0,
            }),
          ],
          texture,
        }),
      });
      return created;
    })(createQuadBatch());
    reserveQuadBatch(batch, 1);
    batch.data.instanceCount = 1;
    batch.data.ids[0] = 0;
    prepareScene2DRender(state, batch);

    wgpuQuadBatchRenderer.submit(state, getOrCreateRenderProxy2D(state, batch));

    const data = getWgpuRenderStateRuntime(state).quadBatchWriterInstanceData;
    expect(data[0]).toBeCloseTo(40);
    expect(data[3]).toBeCloseTo(20);
    expect(data[6]).toBeCloseTo(20 / 64);
    expect(data[7]).toBeCloseTo(0);
    expect(data[8]).toBeCloseTo(0);
    expect(data[9]).toBeCloseTo(40 / 64);
    expect(data[10]).toBeCloseTo(-20 / 64);
    expect(data[11]).toBeCloseTo(0);
    submitWgpuFrame(state);
  });

  it('packs libGDX counterclockwise regions with the opposite affine UV axes', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuRenderTextureResolver(state);
    registerWgpuStandardMaterial(state);
    const texture = createRenderTexture({ height: 64, width: 64 });
    renderIntoWgpuRenderTexture(state, texture, () => {}, { color: [0, 0, 0, 0], depth: 1.0, stencil: 0 });
    const batch = ((created) => {
      Object.assign(created.data, {
        atlas: createTextureAtlas({
          regions: [
            createTextureAtlasRegion({
              height: 40,
              id: 0,
              rotation: TextureAtlasRotation.Counterclockwise90,
              width: 20,
              x: 0,
              y: 0,
            }),
          ],
          texture,
        }),
      });
      return created;
    })(createQuadBatch());
    reserveQuadBatch(batch, 1);
    batch.data.instanceCount = 1;
    batch.data.ids[0] = 0;
    prepareScene2DRender(state, batch);

    wgpuQuadBatchRenderer.submit(state, getOrCreateRenderProxy2D(state, batch));

    const data = getWgpuRenderStateRuntime(state).quadBatchWriterInstanceData;
    expect(data[6]).toBeCloseTo(0);
    expect(data[7]).toBeCloseTo(40 / 64);
    expect(data[9]).toBeCloseTo(-40 / 64);
    expect(data[10]).toBeCloseTo(20 / 64);
    submitWgpuFrame(state);
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
