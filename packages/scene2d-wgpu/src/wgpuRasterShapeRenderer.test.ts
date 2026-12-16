import { EntityRuntimeKey } from '@flighthq/entity/contract';
import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability } from '@flighthq/image/contract';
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
  appendShapeEndFill,
  appendShapeRectangle,
  createShape,
  ShapeKind,
} from '@flighthq/shape/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { describe, expect, it, vi } from 'vitest';

import { wgpuMeshShapeRenderer } from './wgpuMeshShapeRenderer.ts';
import { wgpuRasterShapeRenderer, drawWgpuRasterShape } from './wgpuRasterShapeRenderer.ts';
import { wgpuShapeRenderer } from './wgpuShape.ts';
import { getWgpuShapeData } from './wgpuShapeData.ts';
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

// Records each raster surface the host creates, and the replay transform set on it.
function recordTestRasterSurfaces(state: { canvasHost: unknown }): {
  sizes: number[][];
  transforms: number[][];
} {
  const record = { sizes: [] as number[][], transforms: [] as number[][] };
  const host = state.canvasHost as HostCanvasCapability;
  const createSurface = host.createSurface;
  host.createSurface = (width: number, height: number) => {
    record.sizes.push([width, height]);
    const surface = createSurface(width, height) as unknown as { context: CanvasRenderingContext2D };
    const setTransform = surface.context.setTransform.bind(surface.context);
    surface.context.setTransform = ((...args: number[]) => {
      if (args[0] !== 1) record.transforms.push(args);
      (setTransform as (...values: number[]) => void)(...args);
    }) as never;
    return surface as unknown as CanvasSurface;
  };
  return record;
}

// A plain solid rectangle — precisely the shape the mesh strategy would tessellate.
function solidShape() {
  const shape = createShape();
  appendShapeBeginFill(shape, 0x00cc00ff);
  appendShapeRectangle(shape, 8, 8, 32, 24);
  appendShapeEndFill(shape);
  return shape;
}

describe('drawWgpuRasterShape', () => {
  it('rasterizes over bounds grown to whole pixels, so fractional bounds keep the texel grid on the pixel grid', async () => {
    vi.mocked(flightNode.getNodeLocalBoundsRectangle).mockImplementation((() => ({
      x: 0.5,
      y: 0.25,
      width: 10,
      height: 2,
    })) as never);
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const created = recordTestRasterSurfaces(state);
    state.pixelRatio = 1.5;
    registerWgpuStandardMaterial(state);
    registerWgpuShapeRasterizer(state, vi.fn());

    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }));

    // Device span x 0.75..15.75 grows to 0..16 and y 0.375..3.375 to 0..4, replayed from the grid origin.
    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[16, 4]]);
    expect(created.transforms[0].map((value) => value + 0)).toEqual([1.5, 0, 0, 1.5, 0, 0]);
  });

  // The newest quad's sampled texture extent: the axis-aligned UV width and height.
  function lastQuadUvExtent(state: Awaited<ReturnType<typeof createWgpuRenderStateForTest>>): [number, number] {
    const runtime = getWgpuRenderStateRuntime(state);
    const base = (runtime.quadBatchWriterCount - 1) * 13;
    return [runtime.quadBatchWriterInstanceData[base + 8], runtime.quadBatchWriterInstanceData[base + 11]];
  }

  async function screenState() {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const created = recordTestRasterSurfaces(state);
    registerWgpuStandardMaterial(state);
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);
    return { created, rasterizer, state };
  }

  function screenNode(scaleX: number, scaleY: number): RenderProxy2D {
    const node = makeShapeProxy({ commands: solidShape().data.commands, version: 1, rasterScaleMode: 'screen' });
    node.transform2D.a = scaleX;
    node.transform2D.d = scaleY;
    return node;
  }

  it('rasterizes at the on-screen scale on each axis under screen', async () => {
    // The 64 x 48 bounds at 3x by 0.5x on a 1x display: 192 by 24 pixels, where 'display' gives 64 by 48.
    const { created, state } = await screenState();
    drawWgpuRasterShape(state, screenNode(3, 0.5));
    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[192, 24]]);
    expect(lastQuadUvExtent(state)).toEqual([1, 1]);
  });

  it('grows the backing per axis and samples a smaller raster from its corner', async () => {
    const { created, rasterizer, state } = await screenState();
    const node = screenNode(3, 0.5);
    drawWgpuRasterShape(state, node);
    node.transform2D.a = 1;
    node.transform2D.d = 1;
    drawWgpuRasterShape(state, node);
    node.transform2D.a = 0.5;
    node.transform2D.d = 0.5;
    drawWgpuRasterShape(state, node);
    // Each side grows to the largest raster so far; the last, smaller raster reuses the backing.
    expect(created.sizes.filter(([width]) => width > 1)).toEqual([
      [192, 24],
      [192, 48],
    ]);
    expect(rasterizer).toHaveBeenCalledTimes(3);
    // The instance data is Float32Array, so the 32 / 192 fraction is stored at single precision.
    expect(lastQuadUvExtent(state)).toEqual([Math.fround(32 / 192), 24 / 48]);
  });

  it('keeps the outgrown backing alive for a draw queued earlier in the frame', async () => {
    // Growing mid-frame replaces the texture an earlier draw this frame already recorded; it is retired
    // to the frame's post-submit list rather than destroyed while that draw is still queued.
    const { state } = await screenState();
    const node = screenNode(1, 1);
    drawWgpuRasterShape(state, node);
    const runtime = getWgpuRenderStateRuntime(state);
    const image = getWgpuShapeData(node.rendererData!)!.image!;
    const outgrown = runtime.context.textureSourcePremultipliedTextureCache.get(image)!.texture;
    const destroy = vi.spyOn(outgrown, 'destroy');
    node.transform2D.a = 2;
    node.transform2D.d = 2;
    drawWgpuRasterShape(state, node);
    expect(destroy).not.toHaveBeenCalled();
    expect(runtime.retiredTextures).toContain(outgrown);
  });

  it('caps the raster to the device texture limit on each axis', async () => {
    const { created, state } = await screenState();
    const limit = state.device.limits.maxTextureDimension2D;
    drawWgpuRasterShape(state, screenNode(1000, 1000));
    const [width, height] = created.sizes.filter(([w]) => w > 1)[0];
    expect(width).toBeLessThanOrEqual(limit);
    expect(height).toBeLessThanOrEqual(limit);
    expect(Math.min(width, height)).toBeGreaterThanOrEqual(limit - 8);
  });

  it('rasterizes once at a fixed raster scale and ignores later display ratio changes', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const created = recordTestRasterSurfaces(state);
    registerWgpuStandardMaterial(state);
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);
    const node = makeShapeProxy({
      commands: solidShape().data.commands,
      version: 1,
      rasterScale: 4,
      rasterScaleMode: 'fixed',
    });

    drawWgpuRasterShape(state, node);
    state.pixelRatio = 2;
    drawWgpuRasterShape(state, node);

    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[256, 192]]);
    expect(rasterizer).toHaveBeenCalledTimes(1);
  });

  it('rasterizes a fill the mesh path could have tessellated, which is what pinning this strategy means', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const pass = makeMeshPassSpy();
    getWgpuRenderStateRuntime(state).renderPass = pass;
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);

    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }));

    expect(rasterizer).toHaveBeenCalledTimes(1);
    expect(pass.drawIndexed).not.toHaveBeenCalled();
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(1);
  });

  it('replays the whole command stream, not the subset a mesh path could not express', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const shape = solidShape();
    let replayed: readonly unknown[] = [];
    registerWgpuShapeRasterizer(state, (_ctx, commands) => {
      replayed = commands;
    });

    drawWgpuRasterShape(state, makeShapeProxy({ commands: shape.data.commands, version: 1 }));

    expect(replayed).toEqual(shape.data.commands);
  });

  it('reports a ShapeRasterizer miss when no rasterizer is registered', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    enableRenderRegistriesGuards(state, null);

    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }));

    expect(explainRenderRegistriesMisses(state).misses).toContainEqual({
      kind: 'Shape',
      registry: RenderRegistryTable.ShapeRasterizer,
    });
  });

  it('preserves expected surface absence without rasterizing or writing a batch', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);

    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }));

    expect(rasterizer).not.toHaveBeenCalled();
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
  });

  it('does nothing without a render pass, for an empty command list, or with absent renderer data', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const rasterizer = vi.fn();
    registerWgpuShapeRasterizer(state, rasterizer);

    getWgpuRenderStateRuntime(state).renderPass = null;
    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }));
    getWgpuRenderStateRuntime(state).renderPass = makeMeshPassSpy();
    drawWgpuRasterShape(state, makeShapeProxy({ commands: [], version: 1 }));
    drawWgpuRasterShape(state, makeShapeProxy({ commands: solidShape().data.commands, version: 1 }, null));

    expect(rasterizer).not.toHaveBeenCalled();
  });
});

describe('wgpuRasterShapeRenderer', () => {
  it('pins its strategy under ShapeKind, replacing the hybrid shape renderer', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, ShapeKind, wgpuShapeRenderer);
    registerNodeRenderer(state, ShapeKind, wgpuRasterShapeRenderer);
    const registered = getRenderStateRuntime(state).registries.nodeRenderers.get(ShapeKind);
    expect(registered).toBe(wgpuRasterShapeRenderer);
    expect(registered).not.toBe(wgpuShapeRenderer);
    expect(registered).not.toBe(wgpuMeshShapeRenderer);
  });

  it('declares BatchFormat.Quad and the shared shape data lifecycle', () => {
    expect(wgpuRasterShapeRenderer.format).toBe(BatchFormat.Quad);
    expect(typeof wgpuRasterShapeRenderer.createData).toBe('function');
    expect(typeof wgpuRasterShapeRenderer.destroyData).toBe('function');
    expect(wgpuRasterShapeRenderer.submit).toBe(drawWgpuRasterShape);
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
