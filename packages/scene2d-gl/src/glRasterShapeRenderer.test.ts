import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability } from '@flighthq/image/contract';
import * as flightNode from '@flighthq/node/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import { enableRenderRegistriesGuards, explainRenderRegistriesMisses, BatchFormat } from '@flighthq/render/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { appendShapeBeginFill, appendShapeEndFill, appendShapeRectangle, createShape } from '@flighthq/shape/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';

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

import { glRasterShapeRenderer, drawGlRasterShape } from './glRasterShapeRenderer.ts';
import { registerGlShapeRasterizer } from './glShapeRasterizer.ts';
import type { GlShapeRendererData } from './glShapeRendererData.ts';
import { registerGlStandardMaterial } from './glStandardMaterial.ts';
import { createGlState } from './glTestHelper.ts';

// A test that wraps a host handle supplies the host: the resource measures through the registered
// resolver, and clearing after each test keeps this file from covering for another's missing one.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

function createTestSurface(width: number, height: number): CanvasSurface {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return { context: canvas.getContext('2d')! } as unknown as CanvasSurface;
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

function setTestRasterHosts(state: { canvasHost: unknown; imageHost: unknown }): void {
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
    maxTextureSize: 0,
    lastW: 0,
    lastH: 0,
    meshVersion: -1,
    meshes: null,
  };
}

function makeShapeNode(data: Record<string, unknown>, rendererData: unknown = makeShapeData()): RenderProxy2D {
  return {
    source: { data: { commands: [], version: 0, ...data } },
    rendererData,
    blendMode: 0,
    alpha: 1,
    material: null,
    materialData: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
  } as unknown as RenderProxy2D;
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

describe('drawGlRasterShape', () => {
  it('rasterizes over bounds grown to whole pixels, so fractional bounds keep the texel grid on the pixel grid', () => {
    vi.mocked(flightNode.getNodeLocalBoundsRectangle).mockImplementation((() => ({
      x: 0.5,
      y: 0.25,
      width: 10,
      height: 2,
    })) as never);
    const { state } = createGlState();
    setTestRasterHosts(state);
    const created = recordTestRasterSurfaces(state);
    state.pixelRatio = 1.5;
    registerGlStandardMaterial(state);
    registerGlShapeRasterizer(state, vi.fn());

    drawGlRasterShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }));

    // Device span x 0.75..15.75 grows to 0..16 and y 0.375..3.375 to 0..4, replayed from the grid origin.
    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[16, 4]]);
    expect(created.transforms[0].map((value) => value + 0)).toEqual([1.5, 0, 0, 1.5, 0, 0]);
  });

  // The newest quad's sampled texture extent: the axis-aligned UV width and height.
  function lastQuadUvExtent(state: ReturnType<typeof createGlState>['state']): [number, number] {
    const runtime = getGlRenderStateRuntime(state);
    const base = (runtime.quadBatchWriterCount - 1) * 13;
    return [runtime.quadBatchWriterInstanceData[base + 8], runtime.quadBatchWriterInstanceData[base + 11]];
  }

  function screenNode(scaleX: number, scaleY: number): RenderProxy2D {
    const node = makeShapeNode({ commands: solidShape().data.commands, version: 1, rasterScaleMode: 'screen' });
    node.transform2D.a = scaleX;
    node.transform2D.d = scaleY;
    return node;
  }

  it('rasterizes at the on-screen scale on each axis under screen', () => {
    // The 64 x 48 bounds at 3x by 0.5x on a 1x display: 192 by 24 pixels, where 'display' gives 64 by 48.
    const { state } = createGlState();
    setTestRasterHosts(state);
    const created = recordTestRasterSurfaces(state);
    registerGlStandardMaterial(state);
    registerGlShapeRasterizer(state, vi.fn());

    drawGlRasterShape(state, screenNode(3, 0.5));

    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[192, 24]]);
    expect(lastQuadUvExtent(state)).toEqual([1, 1]);
  });

  it('grows the backing per axis and samples a smaller raster from its corner', () => {
    const { state } = createGlState();
    setTestRasterHosts(state);
    const created = recordTestRasterSurfaces(state);
    registerGlStandardMaterial(state);
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);
    const node = screenNode(3, 0.5);

    drawGlRasterShape(state, node);
    node.transform2D.a = 1;
    node.transform2D.d = 1;
    drawGlRasterShape(state, node);
    node.transform2D.a = 0.5;
    node.transform2D.d = 0.5;
    drawGlRasterShape(state, node);

    // Each side grows to the largest raster so far; the last, smaller raster reuses the backing.
    expect(created.sizes.filter(([width]) => width > 1)).toEqual([
      [192, 24],
      [192, 48],
    ]);
    expect(rasterizer).toHaveBeenCalledTimes(3);
    // The instance data is Float32Array, so the 32 / 192 fraction is stored at single precision.
    expect(lastQuadUvExtent(state)).toEqual([Math.fround(32 / 192), 24 / 48]);
  });

  it('caps the raster to the device texture limit on each axis', () => {
    const { state } = createGlState();
    setTestRasterHosts(state);
    const created = recordTestRasterSurfaces(state);
    registerGlStandardMaterial(state);
    registerGlShapeRasterizer(state, vi.fn());
    const node = screenNode(100, 100);
    (node.rendererData as GlShapeRendererData).maxTextureSize = 512;

    drawGlRasterShape(state, node);

    const [width, height] = created.sizes.filter(([w]) => w > 1)[0];
    expect(width).toBeLessThanOrEqual(512);
    expect(height).toBeLessThanOrEqual(512);
    expect(Math.min(width, height)).toBeGreaterThanOrEqual(500);
  });

  it('rasterizes once at a fixed raster scale and ignores later display ratio changes', () => {
    const { state } = createGlState();
    setTestRasterHosts(state);
    const created = recordTestRasterSurfaces(state);
    registerGlStandardMaterial(state);
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);
    const node = makeShapeNode({
      commands: solidShape().data.commands,
      version: 1,
      rasterScale: 4,
      rasterScaleMode: 'fixed',
    });

    drawGlRasterShape(state, node);
    state.pixelRatio = 2;
    drawGlRasterShape(state, node);

    expect(created.sizes.filter(([width]) => width > 1)).toEqual([[256, 192]]);
    expect(rasterizer).toHaveBeenCalledTimes(1);
  });

  it('rasterizes a fill the mesh path could have tessellated, which is what pinning this strategy means', () => {
    // The behavioural difference from glShapeRenderer: no tessellation is attempted first, so a
    // solid rectangle still goes through the canvas replay.
    const { state, gl } = createGlState();
    setTestRasterHosts(state);
    registerGlStandardMaterial(state);
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);

    drawGlRasterShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }));

    expect(rasterizer).toHaveBeenCalledTimes(1);
    expect(gl.drawElements).not.toHaveBeenCalled();
  });

  it('replays the whole command stream, not the subset a mesh path could not express', () => {
    // Why a rasterizing state needs the full canvas command vocabulary rather than some gap set.
    const { state } = createGlState();
    setTestRasterHosts(state);
    registerGlStandardMaterial(state);
    const shape = solidShape();
    let replayed: readonly unknown[] = [];
    registerGlShapeRasterizer(state, (_ctx, commands) => {
      replayed = commands;
    });

    drawGlRasterShape(state, makeShapeNode({ commands: shape.data.commands, version: 1 }));

    expect(replayed).toEqual(shape.data.commands);
  });

  it('reports a ShapeRasterizer miss when no rasterizer is registered', () => {
    const { state } = createGlState();
    enableRenderRegistriesGuards(state, null);
    drawGlRasterShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }));
    expect(explainRenderRegistriesMisses(state).misses).toContainEqual({
      kind: 'Shape',
      registry: RenderRegistryTable.ShapeRasterizer,
    });
  });

  it('preserves expected surface absence without rasterizing or writing a batch', () => {
    const { state } = createGlState();
    registerGlStandardMaterial(state);
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);

    drawGlRasterShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }));

    expect(rasterizer).not.toHaveBeenCalled();
    expect(getGlRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
  });

  it('does nothing for an empty command list or absent renderer data', () => {
    const { state } = createGlState();
    const rasterizer = vi.fn();
    registerGlShapeRasterizer(state, rasterizer);
    drawGlRasterShape(state, makeShapeNode({ commands: [], version: 1 }));
    drawGlRasterShape(state, makeShapeNode({ commands: solidShape().data.commands, version: 1 }, null));
    expect(rasterizer).not.toHaveBeenCalled();
  });
});

describe('glRasterShapeRenderer', () => {
  it('declares BatchFormat.Quad and the shared shape data lifecycle', () => {
    expect(glRasterShapeRenderer.format).toBe(BatchFormat.Quad);
    expect(typeof glRasterShapeRenderer.createData).toBe('function');
    expect(typeof glRasterShapeRenderer.destroyData).toBe('function');
    expect(glRasterShapeRenderer.submit).toBe(drawGlRasterShape);
  });
});
