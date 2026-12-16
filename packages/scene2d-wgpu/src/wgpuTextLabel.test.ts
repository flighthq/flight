import { EntityRuntimeKey } from '@flighthq/entity/contract';
import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability, ImageResource } from '@flighthq/image/contract';
import type { WgpuDevice, WgpuRenderState } from '@flighthq/render-wgpu/contract';
import {
  beginWgpuScreenRenderPassForTest,
  submitWgpuFrame,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';
import { BatchFormat, getRenderStateRuntime, registerNodeRenderer } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { createTextLabel, TextLabelKind } from '@flighthq/text/contract';
import type { TextLabel } from '@flighthq/text/contract';
import * as textlayout from '@flighthq/textlayout/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';
import { describe, expect, it, vi } from 'vitest';

import { registerWgpuStandardMaterial } from './wgpuStandardMaterial.ts';
import { wgpuTextLabelRenderer, drawWgpuTextLabel } from './wgpuTextLabel.ts';

// computeTextLayout stays real; the spy records the parameters each backend passes it.
vi.mock('@flighthq/textlayout/contract', async (importOriginal) => {
  const actual = await importOriginal<typeof TextLayoutContract>();
  return { ...actual, computeTextLayout: vi.fn(actual.computeTextLayout) };
});

// A test that wraps a host handle supplies the host: the resource measures through the registered
// resolver, and clearing after each test keeps this file from covering for another's missing one.
beforeEach(() => {
  registerTestImageDimensionResolver();
});

afterEach(() => {
  unregisterTestImageDimensionResolver();
});

beforeAll(() => installWgpuMock());

// @flighthq/textlayout.computeTextLayout is stubbed to emit one deterministic glyph group.
beforeEach(() => {
  vi.spyOn(textlayout, 'computeTextLayout').mockImplementation(((
    result: { groups: object[] },
    params: { formatRanges: Array<{ format: object }> },
  ) => {
    result.groups.push({
      offsetX: 0,
      offsetY: 0,
      width: 50,
      ascent: 12,
      descent: 4,
      format: params.formatRanges[0]?.format ?? {},
      startIndex: 0,
      endIndex: 5,
      positions: [10, 10, 10, 10, 10],
    });
  }) as never);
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

function createTestCanvasHost(destroyFn: (surface: CanvasSurface) => void = () => {}): HostCanvasCapability {
  return {
    acquire: () => null,
    create: () => null,
    createSurface: createTestSurface,
    destroySurface: destroyFn,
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

interface WgpuTextLabelDataView {
  allocH: number;
  allocW: number;
  image: ImageResource | null;
  surface: CanvasSurface | null;
  lastContentId: number;
  lastPixelRatio: number;
  lastRaster: null;
  logW: number;
  logH: number;
}

function makeTextData(): WgpuTextLabelDataView {
  const surface = createTestSurface(1, 1);
  return {
    allocH: 0,
    allocW: 0,
    image: createImageResource((surface as unknown as { context: CanvasRenderingContext2D }).context.canvas),
    surface,
    lastContentId: -1,
    lastPixelRatio: 0,
    lastRaster: null,
    logW: 0,
    logH: 0,
  };
}

function makeTextProxy(text = '', rendererData: unknown = null): RenderProxy2D {
  const source = createTextLabel();
  source.data.text = text;
  source.data.textFormat = {};
  source.data.width = 200;
  source.data.height = 100;
  return {
    source,
    blendMode: 0,
    alpha: 1,
    material: null,
    materialData: null,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    rendererData,
  } as unknown as RenderProxy2D;
}

describe('drawWgpuTextLabel', () => {
  it('draws text after a tab at the layout tab stop', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    // The stubbed layout gives the tab a 20 px advance, so "cd" starts at 40.
    vi.mocked(textlayout.computeTextLayout).mockImplementation(((
      result: { groups: object[] },
      params: { formatRanges: Array<{ format: object }> },
    ) => {
      result.groups.push({
        offsetX: 0,
        offsetY: 0,
        width: 60,
        ascent: 12,
        descent: 4,
        format: params.formatRanges[0]?.format ?? {},
        startIndex: 0,
        endIndex: 5,
        positions: [10, 10, 20, 10, 10],
      });
    }) as never);
    const calls: [string, number][] = [];
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number) => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation((t: string, x: number) => void calls.push([t, x]));
      return surface;
    };
    drawWgpuTextLabel(state, makeTextProxy('ab\tcd', wgpuTextLabelRenderer.createData!(state, createTextLabel())!));
    expect(calls).toEqual([
      ['ab', 0],
      ['cd', 40],
    ]);
  });

  it('passes the label wrapped trailing whitespace to layout', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const proxy = makeTextProxy('aaaa bbbb', wgpuTextLabelRenderer.createData!(state, createTextLabel())!);
    (proxy.source as TextLabel).data.wrappedTrailingWhitespace = 'preserve';
    vi.mocked(computeTextLayout).mockClear();
    drawWgpuTextLabel(state, proxy);
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wrappedTrailingWhitespace: 'preserve' }),
    );
  });

  it('keeps different text nodes on distinct surfaces and GPU textures in one frame', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const firstData = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;
    const secondData = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;

    drawWgpuTextLabel(state, makeTextProxy('first', firstData));
    drawWgpuTextLabel(state, makeTextProxy('second', secondData));

    const firstView = firstData as unknown as WgpuTextLabelDataView;
    const secondView = secondData as unknown as WgpuTextLabelDataView;
    const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    expect(firstView.surface).not.toBeNull();
    expect(secondView.surface).not.toBeNull();
    expect(firstView.surface).not.toBe(secondView.surface);
    expect(firstView.image).not.toBe(secondView.image);
    expect(cache.get(firstView.image!)?.texture).not.toBe(cache.get(secondView.image!)?.texture);
    submitWgpuFrame(state);
  });

  it('returns early when text is empty', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    expect(() => drawWgpuTextLabel(state, makeTextProxy('', makeTextData()))).not.toThrow();
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(0);
    submitWgpuFrame(state);
  });

  it('writes one instance to the quad-batch writer when text has content', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    drawWgpuTextLabel(state, makeTextProxy('hello', makeTextData()));
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterCount).toBe(1);
    submitWgpuFrame(state);
  });

  it('rasterizes packed run alpha into the canvas color', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const styles: Array<string | CanvasGradient | CanvasPattern> = [];
    const wrappedCreateSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(function (this: CanvasRenderingContext2D) {
        styles.push(this.fillStyle);
      });
      return surface;
    };
    state.canvasHost = {
      ...createTestCanvasHost(),
      createSurface: wrappedCreateSurface,
    } as unknown as typeof state.canvasHost;
    state.imageHost = createTestImageHost() as unknown as typeof state.imageHost;
    const data = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;
    const proxy = makeTextProxy('hello', data);
    (proxy.source as ReturnType<typeof createTextLabel>).data.textFormat = { color: 0xff000080 };

    drawWgpuTextLabel(state, proxy);

    expect(styles).toEqual(['rgba(255, 0, 0, 0.5019607843137255)']);
    submitWgpuFrame(state);
  });

  it('rasterizes with the letter spacing layout measured', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const spacings: string[] = [];
    const wrappedCreateSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(function (this: CanvasRenderingContext2D) {
        spacings.push(this.letterSpacing);
      });
      return surface;
    };
    state.canvasHost = {
      ...createTestCanvasHost(),
      createSurface: wrappedCreateSurface,
    } as unknown as typeof state.canvasHost;
    state.imageHost = createTestImageHost() as unknown as typeof state.imageHost;
    const data = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;
    const proxy = makeTextProxy('spaced', data);
    (proxy.source as ReturnType<typeof createTextLabel>).data.textFormat = { letterSpacing: 3 };

    drawWgpuTextLabel(state, proxy);

    expect(spacings).toEqual(['3px']);
    submitWgpuFrame(state);
  });
  it('draws with the kerning layout measured', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const kernings: string[] = [];
    const wrappedCreateSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(function (this: CanvasRenderingContext2D) {
        kernings.push(this.fontKerning);
      });
      return surface;
    };
    state.canvasHost = {
      ...createTestCanvasHost(),
      createSurface: wrappedCreateSurface,
    } as unknown as typeof state.canvasHost;
    state.imageHost = createTestImageHost() as unknown as typeof state.imageHost;
    const data = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;
    const proxy = makeTextProxy('spaced', data);
    (proxy.source as ReturnType<typeof createTextLabel>).data.textFormat = { kerning: false };

    drawWgpuTextLabel(state, proxy);

    expect(kernings).toEqual(['none']);
    submitWgpuFrame(state);
  });

  it('rasterizes at a fixed raster scale and again when the raster changes', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const proxy = makeTextProxy('hello', makeTextData());
    const label = proxy.source as ReturnType<typeof createTextLabel>;
    label.data.rasterScaleMode = 'fixed';
    label.data.rasterScale = 3;
    drawWgpuTextLabel(state, proxy);
    const data = proxy.rendererData as unknown as WgpuTextLabelDataView;
    // A fixed scale ignores the display ratio: the surface is three device pixels per unit.
    expect(data.lastPixelRatio).toBe(3);
    expect(data.allocW).toBe(Math.ceil(data.logW * 3));
    const layout = vi.mocked(textlayout.computeTextLayout);
    const layouts = layout.mock.calls.length;
    label.data.hinting = 'full';
    drawWgpuTextLabel(state, proxy);
    expect(layout.mock.calls.length).toBe(layouts + 1);
    submitWgpuFrame(state);
  });

  it("samples the label with its own smoothing, not the renderer's", async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const proxy = makeTextProxy('hello', makeTextData());
    (proxy.source as ReturnType<typeof createTextLabel>).data.smoothing = false;
    drawWgpuTextLabel(state, proxy);
    expect(getWgpuRenderStateRuntime(state).quadBatchWriterSmoothing).toBe(false);
    submitWgpuFrame(state);
  });

  it('does not re-rasterize when only alpha changes (content version unchanged)', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    registerWgpuStandardMaterial(state);
    const proxy = makeTextProxy('hello', makeTextData());
    drawWgpuTextLabel(state, proxy);
    const updateSpy = vi.spyOn(getWgpuRenderStateRuntime(state).context.textureCache, 'get');
    proxy.alpha = 0.5;
    drawWgpuTextLabel(state, proxy);
    // Version is unchanged, so the rasterization block is skipped entirely on the second draw.
    expect((proxy.rendererData as any).lastContentId).toBe(0);
    submitWgpuFrame(state);
    updateSpy.mockRestore();
  });
});

describe('wgpuTextLabelRenderer', () => {
  it('registers wgpuTextLabelRenderer under TextLabelKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, TextLabelKind, wgpuTextLabelRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(TextLabelKind)).toBe(wgpuTextLabelRenderer);
  });

  it('declares BatchFormat.Quad', () => {
    expect(wgpuTextLabelRenderer.format).toBe(BatchFormat.Quad);
  });

  it('has createData and submit functions', () => {
    expect(typeof wgpuTextLabelRenderer.createData).toBe('function');
    expect(typeof wgpuTextLabelRenderer.submit).toBe('function');
  });

  it('removes the GPU cache entry before returning the node surface to its creator', async () => {
    const order: string[] = [];
    let trackOrder = false;
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    let trackedImage: ImageResource | null = null;
    state.canvasHost = createTestCanvasHost(() => {
      if (!trackOrder) return;
      order.push('surface');
      if (trackedImage !== null) expect(cache.has(trackedImage)).toBe(false);
    });
    state.imageHost = createTestImageHost();
    registerWgpuStandardMaterial(state);
    const data = wgpuTextLabelRenderer.createData!(state, createTextLabel())!;
    drawWgpuTextLabel(state, makeTextProxy('owned', data));
    const dataView = data as unknown as WgpuTextLabelDataView;
    const image = dataView.image!;
    trackedImage = image;
    const entry = cache.get(image)!;
    submitWgpuFrame(state);
    vi.spyOn(entry.texture, 'destroy').mockImplementation(() => {
      order.push('texture');
    });
    trackOrder = true;

    wgpuTextLabelRenderer.destroyData!(state, data);

    expect(cache.has(image)).toBe(false);
    expect(order).toEqual(['texture', 'surface']);
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
