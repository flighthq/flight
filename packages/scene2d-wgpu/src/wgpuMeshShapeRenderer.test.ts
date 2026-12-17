import { EntityRuntimeKey } from '@flighthq/entity/contract';
import * as flightNode from '@flighthq/node/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import type { WgpuRenderPassEncoder, WgpuDevice, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import {
  enableRenderRegistriesGuards,
  explainRenderRegistriesMisses,
  BatchFormat,
  getRenderStateRuntime,
  registerNodeRenderer,
} from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import {
  appendShapeBeginFill,
  appendShapeBeginGradientFill,
  appendShapeEndFill,
  appendShapeRectangle,
  createShape,
  ShapeKind,
} from '@flighthq/shape/contract';
import { describe, expect, it } from 'vitest';

import { wgpuMeshShapeRenderer, drawWgpuMeshShape } from './wgpuMeshShapeRenderer.ts';
import { wgpuRasterShapeRenderer } from './wgpuRasterShapeRenderer.ts';
import { wgpuShapeRenderer } from './wgpuShape.ts';
import { registerWgpuShapeRasterizer } from './wgpuShapeRasterizer.ts';

beforeAll(() => installWgpuMock());

beforeEach(() => {
  vi.spyOn(flightNode, 'getNodeLocalBoundsRectangle').mockImplementation((() => ({
    x: 0,
    y: 0,
    width: 64,
    height: 48,
  })) as never);
  vi.spyOn(flightNode, 'getNodeLocalContentRevision').mockImplementation(
    ((source: { data?: { version?: number } } | null | undefined) => source?.data?.version ?? 0) as never,
  );
});

afterEach(() => vi.restoreAllMocks());

function makeShapeData() {
  return {
    surface: null,
    lastContentId: -1,
    allocH: 0,
    allocW: 0,
    lastPixelRatioX: 0,
    lastPixelRatioY: 0,
    lastW: 0,
    lastH: 0,
    meshVersion: -1,
    meshes: null,
    meshBuffers: {
      vertexBuffers: [],
      vertexCapacities: [],
      indexBuffers: [],
      indexCapacities: [],
      uniformBuffers: [],
      bindGroups: [],
      colorScaleBiasUniformBuffers: [],
      colorScaleBiasBindGroups: [],
    },
  };
}

function makeShapeProxy(data: Record<string, unknown>, rendererData: unknown = makeShapeData()): RenderProxy2D {
  return {
    source: { data: { commands: [], version: 0, ...data } },
    blendMode: 0,
    alpha: 1,
    material: null,
    materialData: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    rendererData,
  } as unknown as RenderProxy2D;
}

function makeMeshPassSpy(): WgpuRenderPassEncoder {
  return {
    setPipeline: vi.fn(),
    setBindGroup: vi.fn(),
    setVertexBuffer: vi.fn(),
    setIndexBuffer: vi.fn(),
    setStencilReference: vi.fn(),
    draw: vi.fn(),
    drawIndexed: vi.fn(),
    end: vi.fn(),
  } as unknown as WgpuRenderPassEncoder;
}

function gradientShape() {
  const shape = createShape();
  appendShapeBeginGradientFill(shape, 'linear', [0xff0000ff, 0x0000ffff], [1, 1], [0, 255], null);
  appendShapeRectangle(shape, 8, 8, 32, 24);
  appendShapeEndFill(shape);
  return shape;
}

describe('drawWgpuMeshShape', () => {
  it('draws a solid fill as a GPU mesh and reports that it drew', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const pass = makeMeshPassSpy();
    getWgpuRenderStateRuntime(state).renderPass = pass;
    const shape = createShape();
    appendShapeBeginFill(shape, 0x00cc00ff);
    appendShapeRectangle(shape, 8, 8, 32, 24);
    appendShapeEndFill(shape);

    expect(drawWgpuMeshShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }))).toBe(true);
    expect(pass.drawIndexed).toHaveBeenCalled();
  });

  it('reports false for a fill with no tessellated form, which is the hybrid fall-through signal', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    expect(drawWgpuMeshShape(state, makeShapeProxy({ commands: gradientShape().data.commands, version: 1 }))).toBe(
      false,
    );
  });

  it('reports false with no render pass, an empty command list, or absent renderer data', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const shape = createShape();
    appendShapeBeginFill(shape, 0x00cc00ff);
    appendShapeRectangle(shape, 8, 8, 32, 24);
    appendShapeEndFill(shape);

    getWgpuRenderStateRuntime(state).renderPass = null;
    expect(drawWgpuMeshShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }))).toBe(false);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    expect(drawWgpuMeshShape(state, makeShapeProxy({ commands: [], version: 1 }))).toBe(false);
    expect(drawWgpuMeshShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }, null))).toBe(false);
  });
});

describe('wgpuMeshShapeRenderer', () => {
  it('pins its strategy under ShapeKind, replacing the hybrid shape renderer', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, ShapeKind, wgpuShapeRenderer);
    registerNodeRenderer(state, ShapeKind, wgpuMeshShapeRenderer);
    const registered = getRenderStateRuntime(state).registries.nodeRenderers.get(ShapeKind);
    expect(registered).toBe(wgpuMeshShapeRenderer);
    expect(registered).not.toBe(wgpuShapeRenderer);
    expect(registered).not.toBe(wgpuRasterShapeRenderer);
  });

  it('declares BatchFormat.Quad and the shared shape data lifecycle', () => {
    expect(wgpuMeshShapeRenderer.format).toBe(BatchFormat.Quad);
    expect(typeof wgpuMeshShapeRenderer.createData).toBe('function');
    expect(typeof wgpuMeshShapeRenderer.destroyData).toBe('function');
  });

  it('reports no miss for a shape with nothing to draw', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    enableRenderRegistriesGuards(state, null);
    const regionless = createShape();
    appendShapeBeginFill(regionless, 0x00cc00ff);
    appendShapeEndFill(regionless);

    wgpuMeshShapeRenderer.submit!(state, makeShapeProxy({ commands: [], version: 1 }));
    wgpuMeshShapeRenderer.submit!(state, makeShapeProxy({ commands: regionless.data.commands, version: 1 }));

    expect(explainRenderRegistriesMisses(state).misses).toEqual([]);
  });

  it('never rasterizes, even with a rasterizer registered and a fill that cannot tessellate', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);

    wgpuMeshShapeRenderer.submit!(state, makeShapeProxy({ commands: gradientShape().data.commands, version: 1 }));

    expect(rasterizer).not.toHaveBeenCalled();
  });

  it('reports a ShapeRasterizer miss rather than silently dropping an untessellatable fill', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    enableRenderRegistriesGuards(state, null);

    wgpuMeshShapeRenderer.submit!(state, makeShapeProxy({ commands: gradientShape().data.commands, version: 1 }));

    expect(explainRenderRegistriesMisses(state).misses).toContainEqual({
      kind: 'Shape',
      registry: RenderRegistryTable.ShapeRasterizer,
    });
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
