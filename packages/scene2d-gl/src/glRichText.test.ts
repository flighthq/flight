import {
  createImageResource,
  registerTestImageDimensionResolver,
  unregisterTestImageDimensionResolver,
} from '@flighthq/image/contract';
import type { HostImageCapability, ImageResource } from '@flighthq/image/contract';
import type { RendererData } from '@flighthq/node/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { createRichText, getRichTextRuntime, getTextLayoutResult } from '@flighthq/text/contract';
import type { RichText, TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import { enableTextInput } from '@flighthq/textinput/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';

import {
  createGlRichTextData,
  glRichTextRenderer,
  destroyGlRichTextData,
  drawGlRichText,
  drawGlRichTextWithOverlay,
  initializeGlRichTextData,
  registerGlTextInputOverlay,
} from './glRichText.ts';
import { createGlState } from './glTestHelper.ts';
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

function makeRichTextNode(rendererData: unknown = { surface: createTestSurface(1, 1) }): RenderProxy2D {
  const richText = createRichText();
  return {
    source: richText,
    blendMode: 0,
    alpha: 1,
    transform2D: { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 },
    rendererData,
  } as unknown as RenderProxy2D;
}

function createTestSurface(width: number, height: number): CanvasSurface {
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  return { context: canvas.getContext('2d')! } as unknown as CanvasSurface;
}

function installTestHosts(
  state: { canvasHost: unknown; imageHost: unknown },
  destroySurface: (surface: CanvasSurface) => void = () => {},
): void {
  state.canvasHost = {
    acquire: () => null,
    create: () => null,
    createSurface: createTestSurface,
    destroySurface,
    release() {},
  } satisfies HostCanvasCapability;
  state.imageHost = {
    createImageFromSurface(surface) {
      return createImageResource((surface as unknown as { context: CanvasRenderingContext2D }).context.canvas);
    },
    loadImageFromUrl: () => Promise.reject(new Error('not implemented')),
  } satisfies HostImageCapability;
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

describe('createGlRichTextData', () => {
  it('starts without a raster surface until the node first draws', () => {
    const { state } = createGlState();
    const data = createGlRichTextData(state, createRichText()) as RendererData & {
      surface: CanvasSurface | null;
    };
    expect(data.surface).toBeNull();
  });
});

describe('destroyGlRichTextData', () => {
  it('removes the GPU cache entry before returning the node surface to its creator', () => {
    const order: string[] = [];
    const { state, gl } = createGlState();
    const cache = getGlRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    installTestHosts(state, () => {
      order.push('surface');
    });
    const data = createGlRichTextData(state, createRichText());
    const proxy = makeRichTextNode(data);
    (proxy.source as RichText).data.text = 'owned';
    drawGlRichText(state, proxy);
    // Clear tracking from the draw phase's internal surface resizing.
    order.length = 0;
    const owned = data as RendererData & { image: ImageResource; surface: CanvasSurface };
    const image = owned.image;
    const entry = cache.get(image)!;
    vi.spyOn(gl, 'deleteTexture').mockImplementation((texture) => {
      if (texture === entry.texture) order.push('texture');
    });

    destroyGlRichTextData(state, data);

    expect(cache.has(image)).toBe(false);
    expect(order).toEqual(['texture', 'surface']);
  });

  it('is a no-op when no surface was allocated', () => {
    const { state, gl } = createGlState();
    const deleteSpy = vi.spyOn(gl, 'deleteTexture');
    destroyGlRichTextData(state, createGlRichTextData(state, createRichText()));
    expect(deleteSpy).not.toHaveBeenCalled();
  });
});

describe('drawGlRichText', () => {
  it('passes the node wrapped trailing whitespace to layout', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const proxy = makeRichTextNode(createGlRichTextData(state, createRichText()));
    Object.assign((proxy.source as RichText).data, { text: 'aaaa bbbb', wordWrap: true });
    (proxy.source as RichText).data.wrappedTrailingWhitespace = 'preserve';
    vi.mocked(computeTextLayout).mockClear();
    drawGlRichText(state, proxy);
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wordWrap: true, wrappedTrailingWhitespace: 'preserve' }),
    );
  });

  it('keeps different text nodes on distinct surfaces and GPU textures in one frame', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const firstData = createGlRichTextData(state, createRichText());
    const secondData = createGlRichTextData(state, createRichText());
    const first = makeRichTextNode(firstData);
    const second = makeRichTextNode(secondData);
    (first.source as RichText).data.text = 'first';
    (second.source as RichText).data.text = 'second';

    drawGlRichText(state, first);
    drawGlRichText(state, second);

    const firstOwned = firstData as RendererData & { image: ImageResource; surface: CanvasSurface };
    const secondOwned = secondData as RendererData & { image: ImageResource; surface: CanvasSurface };
    const cache = getGlRenderStateRuntime(state).context.textureSourcePremultipliedTextureCache;
    const firstSurface = firstOwned.surface;
    const firstImage = firstOwned.image;
    expect(firstOwned.surface).not.toBe(secondOwned.surface);
    expect(firstOwned.image).not.toBe(secondOwned.image);
    expect(cache.get(firstOwned.image)?.texture).not.toBe(cache.get(secondOwned.image)?.texture);

    drawGlRichText(state, first);
    // The new canvas-seam pattern recreates surfaces on each draw (destroy + create at the measurement
    // size, then again at the final pixel size), so surface/image identity is not preserved across draws.
    // Verify the node still holds a valid surface and image after re-draw.
    expect(firstOwned.surface).not.toBeNull();
    expect(firstOwned.image).not.toBeNull();
  });

  it('binds the active bitmap shader when drawing rich text', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const renderProxy = makeRichTextNode();
    (renderProxy.source as RichText).data.text = 'hello';

    // The default bitmap shader is compiled on FIRST USE and is null until then, so this first draw is
    // what brings it into existence — spying before it would attach to nothing. A `!` here would only
    // silence the type error announcing that, which is how this test previously passed typecheck and
    // failed at runtime. Draw once to force the compile, then spy on the real object and draw again.
    drawGlRichText(state, renderProxy);
    const shader = getGlRenderStateRuntime(state).defaultBitmapShader;
    expect(shader).not.toBeNull();

    const bindSpy = vi.spyOn(shader!, 'bind');
    drawGlRichText(state, renderProxy);

    expect(bindSpy).toHaveBeenCalledWith(state.gl, state, renderProxy);
  });

  it('returns early without drawing when text and chrome are empty', () => {
    const { state, gl } = createGlState();
    drawGlRichText(state, makeRichTextNode());
    expect(gl.drawElements).not.toHaveBeenCalled();
  });

  it('draws when text is non-empty', () => {
    const { state, gl } = createGlState();
    installTestHosts(state);
    const renderProxy = makeRichTextNode();
    (renderProxy.source as RichText).data.text = 'hello';
    drawGlRichText(state, renderProxy);
    expect(gl.drawElements).toHaveBeenCalled();
  });

  it('draws resolved multi-format spans', () => {
    const { state, gl } = createGlState();
    installTestHosts(state);
    const renderProxy = makeRichTextNode();
    const node = renderProxy.source as RichText;
    node.data.text = 'BoldGreen';
    node.data.textFormatRanges = [
      createTextFormatRange({ bold: true }, 0, 4),
      createTextFormatRange({ color: 0x00ff00ff }, 4, 9),
    ];
    drawGlRichText(state, renderProxy);
    expect(gl.drawElements).toHaveBeenCalled();
  });

  it('lays out unspaced where the surface context cannot apply letter spacing', () => {
    const { state } = createGlState();
    installTestHosts(state);
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number) => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'measureText').mockImplementation(
        (t: string) => ({ width: t.length * 7 }) as TextMetrics,
      );
      return surface;
    };
    const renderProxy = makeRichTextNode();
    const premade = (renderProxy.rendererData as RendererData & { surface: CanvasSurface }).surface;
    vi.spyOn(premade.context, 'measureText').mockImplementation(
      (t: string) => ({ width: t.length * 7 }) as TextMetrics,
    );
    const node = renderProxy.source as RichText;
    node.data.text = 'ab';
    node.data.textFormatRanges = [createTextFormatRange({ letterSpacing: 10 }, 0, 2)];
    withoutCanvasTextFormat(['letterSpacing'], () => drawGlRichText(state, renderProxy));
    // The surface draws "ab" 14 px wide; no trailing spacing comes off what was never measured.
    expect(getTextLayoutResult(getRichTextRuntime(node) as unknown as TextLabelRuntime).lineWidths[0]).toBe(14);
  });
  it('draws each run with its own letter spacing, resetting it for a run that sets none', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const spacings: string[] = [];
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number) => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(() => spacings.push(surface.context.letterSpacing));
      return surface;
    };
    const renderProxy = makeRichTextNode();
    const node = renderProxy.source as RichText;
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ letterSpacing: 4 }, 0, 4), createTextFormatRange({}, 4, 10)];

    drawGlRichText(state, renderProxy);

    expect(spacings).toEqual(['4px', '0px']);
  });
  it('draws each run with its own kerning, restoring it for a run that sets none', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const kernings: string[] = [];
    (state.canvasHost as HostCanvasCapability).createSurface = (w: number, h: number) => {
      const surface = createTestSurface(w, h);
      vi.spyOn(surface.context, 'fillText').mockImplementation(() => kernings.push(surface.context.fontKerning));
      return surface;
    };
    const renderProxy = makeRichTextNode();
    const node = renderProxy.source as RichText;
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ kerning: false }, 0, 4), createTextFormatRange({}, 4, 10)];

    drawGlRichText(state, renderProxy);

    expect(kernings).toEqual(['none', 'normal']);
  });

  it('draws field chrome even when text is empty', () => {
    const { state, gl } = createGlState();
    installTestHosts(state);
    const renderProxy = makeRichTextNode();
    (renderProxy.source as RichText).data.background = true;
    drawGlRichText(state, renderProxy);
    expect(gl.drawElements).toHaveBeenCalled();
  });
});

describe('drawGlRichTextWithOverlay', () => {
  it('runs an optional canvas overlay after layout', () => {
    const { state } = createGlState();
    installTestHosts(state);
    const renderProxy = makeRichTextNode();
    (renderProxy.source as RichText).data.text = 'hello';
    const overlay = vi.fn();

    drawGlRichTextWithOverlay(state, renderProxy, overlay);

    expect(overlay).toHaveBeenCalled();
  });
});

describe('glRichTextRenderer', () => {
  it('has a createData function', () => {
    expect(typeof glRichTextRenderer.createData).toBe('function');
  });

  it('has a submit function pointing to drawGlRichText', () => {
    expect(glRichTextRenderer.submit).toBe(drawGlRichText);
  });
});

describe('initializeGlRichTextData', () => {
  it('is the construction initializer of createGlRichTextData', () => {
    expect(typeof initializeGlRichTextData).toBe('function');
  });
});
describe('registerGlTextInputOverlay', () => {
  it('invokes the registered overlay only for a RichText with an input slot', () => {
    const overlay = vi.fn();
    registerGlTextInputOverlay(overlay);
    const { state } = createGlState();
    installTestHosts(state);

    const plain = makeRichTextNode();
    (plain.source as RichText).data.text = 'x';
    drawGlRichText(state, plain);
    expect(overlay).not.toHaveBeenCalled();

    const editable = makeRichTextNode();
    (editable.source as RichText).data.text = 'x';
    enableTextInput(editable.source as RichText);
    drawGlRichText(state, editable);
    expect(overlay).toHaveBeenCalled();
  });
});
