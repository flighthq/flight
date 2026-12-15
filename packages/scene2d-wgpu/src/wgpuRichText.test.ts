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
  getWgpuRenderStateRuntime,
  submitWgpuFrame,
  createWgpuDeviceState,
  createWgpuRenderStateRuntime,
} from '@flighthq/render-wgpu/contract';
import { createWgpuRenderStateForTest, installWgpuMock } from '@flighthq/render-wgpu/contract';
import {
  getOrCreateRenderProxy2D,
  prepareScene2DRender,
  getRenderStateRuntime,
  registerNodeRenderer,
} from '@flighthq/render/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { createRichText, getRichTextRuntime, getTextLayoutResult, RichTextKind } from '@flighthq/text/contract';
import type { TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import { enableTextInput } from '@flighthq/textinput/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';
import { describe, expect, it, vi } from 'vitest';

import { getWgpuRendererData } from './wgpuRendererData.ts';
import {
  createWgpuRichTextData,
  wgpuRichTextRenderer,
  destroyWgpuRichTextData,
  drawWgpuRichText,
  drawWgpuRichTextWithOverlay,
  registerWgpuTextInputOverlay,
} from './wgpuRichText.ts';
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

beforeAll(() => {
  installWgpuMock();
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

function createTestCanvasHost(onDestroy: (surface: CanvasSurface) => void = () => {}): HostCanvasCapability {
  return {
    acquire: () => null,
    create: () => null,
    createSurface: createTestSurface,
    destroySurface: onDestroy,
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

function setTestHosts(
  state: { canvasHost: unknown; imageHost: unknown },
  onDestroy?: (surface: CanvasSurface) => void,
): void {
  state.canvasHost = createTestCanvasHost(onDestroy);
  state.imageHost = createTestImageHost();
}

// Runs `draw` as on an engine whose 2D context lacks `names`.
function withoutCanvasTextFormat<T>(names: readonly string[], draw: () => T): T {
  const prototype = CanvasRenderingContext2D.prototype as unknown as Record<string, unknown>;
  const saved = names.map((name) => [name, Object.getOwnPropertyDescriptor(prototype, name)] as const);
  for (const name of names) delete prototype[name];
  try {
    return draw();
  } finally {
    for (const [name, descriptor] of saved)
      if (descriptor !== undefined) Object.defineProperty(prototype, name, descriptor);
  }
}

describe('createWgpuRichTextData', () => {
  it('starts without a raster surface until the node first draws', () => {
    const data = createWgpuRichTextData({} as never, {} as never);
    expect(getWgpuRendererData<{ surface: CanvasSurface | null }>(data)?.surface).toBeNull();
  });
});

describe('destroyWgpuRichTextData', () => {
  it('removes the GPU cache entry before returning the node surface to its creator', async () => {
    const order: string[] = [];
    let trackOrder = false;
    let trackedImage: ImageResource | null = null;
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    setTestHosts(state, () => {
      if (!trackOrder) return;
      order.push('surface');
      if (trackedImage !== null) expect(cache.has(trackedImage)).toBe(false);
    });
    const source = ((created) => {
      Object.assign(created.data, { height: 40, text: 'owned', width: 100 });
      return created;
    })(createRichText());
    prepareScene2DRender(state, source);
    const proxy = getOrCreateRenderProxy2D(state, source);
    proxy.rendererData = createWgpuRichTextData(state, source);
    drawWgpuRichText(state, proxy);
    const richData = getWgpuRendererData<{ surface: CanvasSurface; image: ImageResource }>(proxy.rendererData)!;
    trackedImage = richData.image;
    const entry = cache.get(richData.image)!;
    submitWgpuFrame(state);
    vi.spyOn(entry.texture, 'destroy').mockImplementation(() => {
      order.push('texture');
    });
    trackOrder = true;

    destroyWgpuRichTextData(state, proxy.rendererData!);

    expect(cache.has(richData.image)).toBe(false);
    expect(order).toEqual(['texture', 'surface']);
  });

  it('is a no-op when no surface was allocated', () => {
    expect(() => destroyWgpuRichTextData({} as never, { image: null, surface: null } as never)).not.toThrow();
  });
});

describe('drawWgpuRichText', () => {
  it('passes the node wrapped trailing whitespace to layout', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    const node = createRichText();
    Object.assign(node.data, { height: 40, text: 'aaaa bbbb', width: 100, wordWrap: true });
    node.data.wrappedTrailingWhitespace = 'preserve';
    prepareScene2DRender(state, node);
    const proxy = getOrCreateRenderProxy2D(state, node);
    proxy.rendererData = createWgpuRichTextData(state, node);
    vi.mocked(computeTextLayout).mockClear();
    drawWgpuRichText(state, proxy);
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wordWrap: true, wrappedTrailingWhitespace: 'preserve' }),
    );
  });

  it('keeps different text nodes on distinct surfaces and GPU textures in one frame', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    const first = ((created) => {
      Object.assign(created.data, { height: 40, text: 'first', width: 100 });
      return created;
    })(createRichText());
    const second = ((created) => {
      Object.assign(created.data, { height: 40, text: 'second', width: 100 });
      return created;
    })(createRichText());
    prepareScene2DRender(state, first);
    prepareScene2DRender(state, second);
    const firstProxy = getOrCreateRenderProxy2D(state, first);
    const secondProxy = getOrCreateRenderProxy2D(state, second);
    firstProxy.rendererData = createWgpuRichTextData(state, first);
    secondProxy.rendererData = createWgpuRichTextData(state, second);

    drawWgpuRichText(state, firstProxy);
    drawWgpuRichText(state, secondProxy);

    const firstOwned = getWgpuRendererData<{ surface: CanvasSurface | null; image: ImageResource | null }>(
      firstProxy.rendererData,
    )!;
    const secondOwned = getWgpuRendererData<{ surface: CanvasSurface | null; image: ImageResource | null }>(
      secondProxy.rendererData,
    )!;
    const cache = getWgpuRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    expect(firstOwned.surface).not.toBeNull();
    expect(secondOwned.surface).not.toBeNull();
    expect(firstOwned.surface).not.toBe(secondOwned.surface);
    expect(firstOwned.image).not.toBe(secondOwned.image);
    expect(cache.get(firstOwned.image!)?.texture).not.toBe(cache.get(secondOwned.image!)?.texture);
    submitWgpuFrame(state);
  });

  it('lays out unspaced where the surface context cannot apply letter spacing', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'measureText').mockImplementation(
        (t: string) => ({ width: t.length * 7 }) as TextMetrics,
      );
      return surface;
    };
    const richText = createRichText();
    Object.assign(richText.data, { height: 40, text: 'ab', width: 200 });
    richText.data.textFormatRanges = [createTextFormatRange({ letterSpacing: 10 }, 0, 2)];
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);
    renderProxy.rendererData = createWgpuRichTextData(state, richText);
    withoutCanvasTextFormat(['letterSpacing'], () => drawWgpuRichText(state, renderProxy));
    // The surface draws "ab" 14 px wide; no trailing spacing comes off what was never measured.
    expect(getTextLayoutResult(getRichTextRuntime(richText) as unknown as TextLabelRuntime).lineWidths[0]).toBe(14);
    submitWgpuFrame(state);
  });
  it('draws each run with its own letter spacing, resetting it for a run that sets none', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    const spacings: string[] = [];
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(() => spacings.push(surface.context.letterSpacing));
      return surface;
    };
    const richText = createRichText();
    Object.assign(richText.data, { height: 40, text: 'widenarrow', width: 200 });
    richText.data.textFormatRanges = [
      createTextFormatRange({ letterSpacing: 4 }, 0, 4),
      createTextFormatRange({}, 4, 10),
    ];
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);
    renderProxy.rendererData = createWgpuRichTextData(state, richText);

    drawWgpuRichText(state, renderProxy);

    expect(spacings).toEqual(['4px', '0px']);
    submitWgpuFrame(state);
  });
  it('draws each run with its own kerning, restoring it for a run that sets none', async () => {
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);
    const kernings: string[] = [];
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number): CanvasSurface => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(() => kernings.push(surface.context.fontKerning));
      return surface;
    };
    const richText = createRichText();
    Object.assign(richText.data, { height: 40, text: 'widenarrow', width: 200 });
    richText.data.textFormatRanges = [
      createTextFormatRange({ kerning: false }, 0, 4),
      createTextFormatRange({}, 4, 10),
    ];
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);
    renderProxy.rendererData = createWgpuRichTextData(state, richText);

    drawWgpuRichText(state, renderProxy);

    expect(kernings).toEqual(['none', 'normal']);
    submitWgpuFrame(state);
  });

  it('does not throw for empty rich text', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);

    const richText = createRichText();
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);

    expect(() => drawWgpuRichText(state, renderProxy)).not.toThrow();
    submitWgpuFrame(state);
  });

  it('does not throw when renderPass is null', async () => {
    const state = await createWgpuRenderStateForTest();
    const richText = createRichText();
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);

    expect(() => drawWgpuRichText(state, renderProxy)).not.toThrow();
  });
});

describe('drawWgpuRichTextWithOverlay', () => {
  it('does not throw for empty rich text', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    const richText = createRichText();
    prepareScene2DRender(state, richText);
    const renderProxy = getOrCreateRenderProxy2D(state, richText);
    expect(() => drawWgpuRichTextWithOverlay(state, renderProxy)).not.toThrow();
    submitWgpuFrame(state);
  });
});

describe('registerWgpuTextInputOverlay', () => {
  it('invokes the registered overlay only for a RichText with an input slot', async () => {
    const overlay = vi.fn();
    registerWgpuTextInputOverlay(overlay);
    const state = await createWgpuRenderStateForTest();
    setTestHosts(state);
    beginWgpuScreenRenderPassForTest(state);

    const plain = ((created) => {
      Object.assign(created.data, { height: 40, text: 'x', width: 100 });
      return created;
    })(createRichText());
    prepareScene2DRender(state, plain);
    const plainProxy = getOrCreateRenderProxy2D(state, plain);
    plainProxy.rendererData = createWgpuRichTextData(state, plain);
    drawWgpuRichText(state, plainProxy);
    expect(overlay).not.toHaveBeenCalled();

    const editable = ((created) => {
      Object.assign(created.data, { height: 40, text: 'x', width: 100 });
      return created;
    })(createRichText());
    enableTextInput(editable);
    prepareScene2DRender(state, editable);
    const editableProxy = getOrCreateRenderProxy2D(state, editable);
    editableProxy.rendererData = createWgpuRichTextData(state, editable);
    drawWgpuRichText(state, editableProxy);
    expect(overlay).toHaveBeenCalled();
    submitWgpuFrame(state);
  });
});

describe('wgpuRichTextRenderer', () => {
  it('registers wgpuRichTextRenderer under RichTextKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, RichTextKind, wgpuRichTextRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(RichTextKind)).toBe(wgpuRichTextRenderer);
  });

  it('has createData and draw functions', () => {
    expect(typeof wgpuRichTextRenderer.createData).toBe('function');
    expect(typeof wgpuRichTextRenderer.submit).toBe('function');
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
