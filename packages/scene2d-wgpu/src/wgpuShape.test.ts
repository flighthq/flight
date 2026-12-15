import { EntityRuntimeKey } from '@flighthq/entity/contract';
import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability } from '@flighthq/image/contract';
import * as flightNode from '@flighthq/node/contract';
import { PathCommand } from '@flighthq/path/contract';
import {
  beginWgpuScreenRenderPassForTest,
  submitWgpuFrame,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderPassEncoder, WgpuDevice, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { BatchFormat, getRenderStateRuntime, registerNodeRenderer } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import {
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapePath,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapeRectangle,
  createShape,
  ShapeKind,
  MorphShapeKind,
} from '@flighthq/shape/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { describe, expect, it } from 'vitest';

import { enableWgpuStrokePathTessellation } from './enableWgpuStrokePathTessellation.ts';
import { wgpuMorphShapeRenderer, wgpuShapeRenderer, drawWgpuShape } from './wgpuShape.ts';
import { registerWgpuShapeRasterizer } from './wgpuShapeRasterizer.ts';
import { registerWgpuStandardMaterial } from './wgpuStandardMaterial.ts';

// A test that wraps a host handle supplies the host: the resource measures through the registered
// resolver, and clearing after each test keeps this file from covering for another's missing one.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

const noopRasterizer = (): void => {};

beforeAll(() => installWgpuMock());

// @flighthq/node's bounds/revision queries expect a real BoundsNode; these tests drive drawWgpuShape with
// lightweight fake proxies, so the two queries are stubbed.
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

afterEach(() => {
  vi.restoreAllMocks();
});

function createTestSurface(width: number, height: number): CanvasSurface {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext('2d')!;
  return {
    get width() {
      return canvas.width;
    },
    set width(value: number) {
      canvas.width = value;
    },
    get height() {
      return canvas.height;
    },
    set height(value: number) {
      canvas.height = value;
    },
    context,
  } as unknown as CanvasSurface;
}

function createTestCanvasHost(): HostCanvasCapability {
  return {
    acquire: () => null,
    create: () => null,
    createSurface: createTestSurface,
    destroySurface() {},
    release() {},
  };
}

function createTestImageHost(): HostImageCapability {
  return {
    createImageFromSurface(surface) {
      return createImageResource((surface as unknown as { context: CanvasRenderingContext2D }).context.canvas);
    },
    loadImageFromUrl: () => Promise.reject(new Error('not implemented')),
  };
}

function setTestHosts(state: { canvasHost: unknown; imageHost: unknown }): void {
  state.canvasHost = createTestCanvasHost();
  state.imageHost = createTestImageHost();
}

// Mirrors createWgpuShapeData: the rasterization surface is absent until a shape actually needs one,
// so a scene drawn entirely through the mesh path carries no canvases.
function makeShapeData() {
  return {
    image: null,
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

function makeShapeProxy(data: Record<string, unknown> = {}, rendererData: unknown = null): RenderProxy2D {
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

describe('drawWgpuShape', () => {
  it('draws a solid fill and open solid stroke as GPU meshes in one shape', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const shape = createShape();
    appendShapeBeginFill(shape, 0x00cc00ff);
    appendShapeRectangle(shape, 8, 8, 32, 24);
    appendShapeEndFill(shape);
    appendShapeLineStyle(shape, 4, 0xff0000ff);
    appendShapeMoveTo(shape, 8, 4);
    appendShapeLineTo(shape, 40, 4);
    const rendererData = wgpuShapeRenderer.createData!(state, shape)!;

    drawWgpuShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }, rendererData));

    const pass = getWgpuRenderStateRuntime(state).renderPass as unknown as {
      drawIndexed: ReturnType<typeof vi.fn>;
    };
    expect(pass.drawIndexed).toHaveBeenCalledTimes(2);
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
    submitWgpuFrame(state);
  });

  it('draws a closed solid stroke ring as one GPU mesh', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    enableWgpuStrokePathTessellation(state);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0xff0000ff);
    appendShapeRectangle(shape, 8, 8, 32, 24);
    const rendererData = wgpuShapeRenderer.createData!(state, shape)!;

    drawWgpuShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }, rendererData));

    const pass = getWgpuRenderStateRuntime(state).renderPass as unknown as {
      drawIndexed: ReturnType<typeof vi.fn>;
    };
    expect(pass.drawIndexed).toHaveBeenCalledTimes(1);
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
    submitWgpuFrame(state);
  });

  it('keeps a closed stroke on the raster lane until stroke-path tessellation is enabled', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const pass = makeMeshPassSpy();
    getWgpuRenderStateRuntime(state).renderPass = pass;
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0xff0000ff);
    appendShapeRectangle(shape, 8, 8, 32, 24);
    const rendererData = wgpuShapeRenderer.createData!(state, shape)!;

    drawWgpuShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }, rendererData));

    expect(pass.drawIndexed).not.toHaveBeenCalled();
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(1);
    submitWgpuFrame(state);
  });

  it('falls back to the raster quad for a self-intersecting stroke centerline', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    enableWgpuStrokePathTessellation(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const pass = makeMeshPassSpy();
    getWgpuRenderStateRuntime(state).renderPass = pass;
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0xff0000ff);
    appendShapePath(
      shape,
      [PathCommand.MOVE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.CLOSE],
      [8, 8, 40, 40, 8, 40, 40, 8],
      'nonZero',
    );
    const rendererData = wgpuShapeRenderer.createData!(state, shape)!;
    const proxy = makeShapeProxy({ commands: shape.data.commands, version: 1 }, rendererData);

    drawWgpuShape(state, proxy);
    // The first draw rasterized, so the surface exists by now — it is allocated on demand, not with the node.
    const surface = (rendererData as unknown as { surface: { width: number; height: number } }).surface;
    let surfaceWidth = surface.width;
    let surfaceHeight = surface.height;
    const setWidth = vi.fn((value: number) => (surfaceWidth = value));
    const setHeight = vi.fn((value: number) => (surfaceHeight = value));
    Object.defineProperty(surface, 'width', { configurable: true, get: () => surfaceWidth, set: setWidth });
    Object.defineProperty(surface, 'height', { configurable: true, get: () => surfaceHeight, set: setHeight });
    (proxy.source as unknown as { data: { version: number } }).data.version = 2;
    drawWgpuShape(state, proxy);

    expect(pass.drawIndexed).not.toHaveBeenCalled();
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(2);
    expect(setWidth).not.toHaveBeenCalled();
    expect(setHeight).not.toHaveBeenCalled();
    submitWgpuFrame(state);
  });

  it('returns early without writing to batch when commands are empty', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    drawWgpuShape(state, makeShapeProxy({ commands: [] }, makeShapeData()));
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
    submitWgpuFrame(state);
  });

  it('returns early without writing to batch when rendererData is null', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    drawWgpuShape(state, makeShapeProxy({ commands: [{}] }, null));
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
    submitWgpuFrame(state);
  });

  it('does not throw when renderPass is null', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    expect(() => drawWgpuShape(state, makeShapeProxy({ commands: [{}] }, makeShapeData()))).not.toThrow();
  });

  it('writes one instance to the quad-batch writer when shape has valid commands and bounds', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    registerWgpuShapeRasterizer(state, noopRasterizer);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    drawWgpuShape(state, makeShapeProxy({ commands: [{}], version: 1 }, makeShapeData()));
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(1);
    submitWgpuFrame(state);
  });
});

describe('wgpuMorphShapeRenderer', () => {
  it('registers wgpuMorphShapeRenderer under MorphShapeKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, MorphShapeKind, wgpuMorphShapeRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(MorphShapeKind)).toBe(wgpuMorphShapeRenderer);
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}

describe('wgpuShapeRenderer', () => {
  it('registers wgpuShapeRenderer under ShapeKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, ShapeKind, wgpuShapeRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(ShapeKind)).toBe(wgpuShapeRenderer);
  });

  it('provides the MorphShape renderer alias', () => {
    expect(wgpuMorphShapeRenderer).toBe(wgpuShapeRenderer);
  });

  it('declares BatchFormat.Quad', () => {
    expect(wgpuShapeRenderer.format).toBe(BatchFormat.Quad);
  });

  it('has createData and submit functions', () => {
    expect(typeof wgpuShapeRenderer.createData).toBe('function');
    expect(typeof wgpuShapeRenderer.submit).toBe('function');
  });
});
