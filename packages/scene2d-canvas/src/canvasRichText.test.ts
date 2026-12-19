import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';
import { createRichText, getRichTextRuntime, getTextLayoutResult } from '@flighthq/text/contract';
import type { TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import { enableTextInput } from '@flighthq/textinput/contract';
import * as textlayout from '@flighthq/textlayout/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';

import {
  canvasRichTextRenderer,
  drawCanvasRichText,
  drawCanvasRichTextIntoPixels,
  drawCanvasRichTextMask,
  registerCanvasTextInputOverlay,
} from './canvasRichText.ts';
import { createCanvasRenderState } from './canvasTestSupport.ts';
function makeState() {
  const canvas = document.createElement('canvas');
  canvas.width = 200;
  canvas.height = 200;
  return createCanvasRenderState(canvas);
}

// Runs `draw` as on an engine whose 2D context lacks `names`. The canvas mock measures each context
// through its own measureText, which ignores spacing and kerning as such an engine would.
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

describe('canvasRichTextRenderer', () => {
  it('has noopRendererData as createData', () => {
    expect(typeof canvasRichTextRenderer.createData).toBe('function');
  });

  it('has drawCanvasRichText as submit', () => {
    expect(canvasRichTextRenderer.submit).toBe(drawCanvasRichText);
  });
});

describe('drawCanvasRichText', () => {
  it('lays out unspaced where the context cannot apply letter spacing', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'ab';
    node.data.defaultTextFormat = { letterSpacing: 10 };
    node.data.textFormat = { letterSpacing: 10 };
    vi.spyOn(state.context, 'measureText').mockImplementation(
      (text: string) => ({ width: text.length * 7 }) as TextMetrics,
    );
    const layout = withoutCanvasTextFormat(['letterSpacing'], () => {
      drawCanvasRichText(state, getOrCreateRenderProxy2D(state, node));
      return getTextLayoutResult(getRichTextRuntime(node) as unknown as TextLabelRuntime);
    });
    // The context draws "ab" 14 px wide; no trailing spacing is taken off what was never measured.
    expect(layout.lineWidths[0]).toBe(14);
  });

  it('lays out kerned where the context cannot turn kerning off', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'ab';
    node.data.defaultTextFormat = { kerning: false };
    node.data.textFormat = { kerning: false };
    // The engine kerns the "ab" pair to 12 px whatever fontKerning would have asked.
    vi.spyOn(state.context, 'measureText').mockImplementation(
      (text: string) => ({ width: text === 'ab' ? 12 : text.length * 7 }) as TextMetrics,
    );
    const layout = withoutCanvasTextFormat(['fontKerning'], () => {
      drawCanvasRichText(state, getOrCreateRenderProxy2D(state, node));
      return getTextLayoutResult(getRichTextRuntime(node) as unknown as TextLabelRuntime);
    });
    // fillText("ab") kerns to 12 px whatever the format says, so layout places the pair kerned.
    expect(layout.groups[0].positions.reduce((sum, advance) => sum + advance, 0)).toBe(12);
  });

  it('draws text after a tab at the layout tab stop', () => {
    const state = makeState();
    vi.spyOn(CanvasRenderingContext2D.prototype, 'measureText').mockImplementation(
      (t: string) => ({ width: t.length * 7 }) as TextMetrics,
    );
    const node = createRichText();
    node.data.text = 'ab\tcd';
    node.data.defaultTextFormat = { tabStops: [40] };
    node.data.textFormat = { tabStops: [40] };
    const calls: [string, number][] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation((t: string, x: number) => void calls.push([t, x]));
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, node));
    expect(calls.map(([t]) => t)).toEqual(['ab', 'cd']);
    expect(calls[1][1] - calls[0][1]).toBe(38);
    vi.restoreAllMocks();
  });

  it('passes the node wrapped trailing whitespace to layout', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'aaaa bbbb';
    node.data.wordWrap = true;
    node.data.wrappedTrailingWhitespace = 'preserve';
    // Spy for this test only: computeTextLayout stays real and records its parameters.
    const layout = vi.spyOn(textlayout, 'computeTextLayout');
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, node));
    expect(layout).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wordWrap: true, wrappedTrailingWhitespace: 'preserve' }),
    );
    layout.mockRestore();
  });

  it('does not throw when text is empty', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = '';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    expect(() => drawCanvasRichText(state, renderProxy)).not.toThrow();
  });

  it('calls fillText when the text field is non-empty', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spy = vi.spyOn(state.context, 'fillText');
    drawCanvasRichText(state, renderProxy);
    expect(spy).toHaveBeenCalled();
  });

  it('renders resolved multi-format spans', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'redbold';
    node.data.textFormatRanges = [
      createTextFormatRange({ color: 0xff0000ff }, 0, 3),
      createTextFormatRange({ bold: true }, 3, 7),
    ];
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spy = vi.spyOn(state.context, 'fillText');

    drawCanvasRichText(state, renderProxy);

    expect(spy).toHaveBeenCalledWith('red', expect.any(Number), expect.any(Number));
    expect(spy).toHaveBeenCalledWith('bold', expect.any(Number), expect.any(Number));
  });

  it('draws each run with its own letter spacing, resetting it for a run that sets none', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ letterSpacing: 4 }, 0, 4), createTextFormatRange({}, 4, 10)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spacings: string[] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => spacings.push(state.context.letterSpacing));

    drawCanvasRichText(state, renderProxy);

    expect(spacings).toEqual(['4px', '0px']);
  });
  it('draws each run with its own kerning, restoring it for a run that sets none', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ kerning: false }, 0, 4), createTextFormatRange({}, 4, 10)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const kernings: string[] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => kernings.push(state.context.fontKerning));

    drawCanvasRichText(state, renderProxy);

    expect(kernings).toEqual(['none', 'normal']);
  });

  it('draws a bullet as the bullet character', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'item';
    node.data.textFormatRanges = [createTextFormatRange({ bullet: true }, 0, 4)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spy = vi.spyOn(state.context, 'fillText');

    drawCanvasRichText(state, renderProxy);

    expect(spy.mock.calls[0][0]).toBe('\u2022');
  });

  it('keeps packed run alpha separate from resolved node alpha', () => {
    const state = makeState();
    const node = createRichText();
    node.alpha = 0.5;
    node.data.text = 'alpha';
    node.data.textFormatRanges = [createTextFormatRange({ color: 0xff000080, underline: true }, 0, 5)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    renderProxy.alpha = node.alpha;
    const fills: Array<{ alpha: number; style: string | CanvasGradient | CanvasPattern }> = [];
    const strokes: Array<{ alpha: number; style: string | CanvasGradient | CanvasPattern }> = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => {
      fills.push({ alpha: state.context.globalAlpha, style: state.context.fillStyle });
    });
    vi.spyOn(state.context, 'stroke').mockImplementation(() => {
      strokes.push({ alpha: state.context.globalAlpha, style: state.context.strokeStyle });
    });

    drawCanvasRichText(state, renderProxy);

    expect(fills).toEqual([{ alpha: 0.5, style: 'rgba(255, 0, 0, 0.5019607843137255)' }]);
    expect(strokes).toEqual([{ alpha: 0.5, style: 'rgba(255, 0, 0, 0.5019607843137255)' }]);
  });
});

describe('drawCanvasRichTextIntoPixels', () => {
  it('paints the same steps the scene renderer paints', () => {
    const field = createPaintedField();
    const state = makeState();
    const sceneCalls = recordCanvasRichTextPaint(state.context);
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, field));

    const { canvas, context } = createPixelCanvasCapability(200, 200);
    const pixelCalls = recordCanvasRichTextPaint(context);
    expect(drawCanvasRichTextIntoPixels(new Uint8Array(200 * 200 * 4), 200, 200, canvas, field)).toBe(true);
    expect(sceneCalls.length).toBeGreaterThan(3);
    expect(pixelCalls).toEqual(sceneCalls);
  });

  it('draws over the caller pixels and returns the surface pixels, then destroys the surface', () => {
    const { canvas, context } = createPixelCanvasCapability(2, 1);
    const order: string[] = [];
    const put = vi.spyOn(context, 'putImageData').mockImplementation(() => order.push('put'));
    vi.spyOn(context, 'fillRect').mockImplementation(() => order.push('paint'));
    const drawn = context.createImageData(2, 1);
    drawn.data.set([1, 2, 3, 4, 5, 6, 7, 8]);
    vi.spyOn(context, 'getImageData').mockImplementation(() => {
      order.push('read');
      return drawn;
    });
    const pixels = new Uint8Array([9, 9, 9, 9, 8, 8, 8, 8]);
    const field = createRichText();
    field.data.background = true;
    expect(drawCanvasRichTextIntoPixels(pixels, 2, 1, canvas, field)).toBe(true);
    expect(Array.from((put.mock.calls[0][0] as ImageData).data)).toEqual([9, 9, 9, 9, 8, 8, 8, 8]);
    expect(order).toEqual(['put', 'paint', 'read']);
    expect(Array.from(pixels)).toEqual([1, 2, 3, 4, 5, 6, 7, 8]);
    expect(canvas.destroySurface).toHaveBeenCalledTimes(1);
  });

  it('refuses pixels that do not fill the extent, or a host with no surface', () => {
    const { canvas } = createPixelCanvasCapability(2, 2);
    const field = createRichText();
    const short = new Uint8Array(15).fill(7);
    expect(drawCanvasRichTextIntoPixels(short, 2, 2, canvas, field)).toBe(false);
    expect(Array.from(short)).toEqual(new Array(15).fill(7));
    expect(drawCanvasRichTextIntoPixels(new Uint8Array(0), 0, 0, canvas, field)).toBe(false);
    expect(canvas.createSurface).not.toHaveBeenCalled();
    vi.mocked(canvas.createSurface).mockReturnValue(null);
    expect(drawCanvasRichTextIntoPixels(new Uint8Array(16), 2, 2, canvas, field)).toBe(false);
  });
});

describe('drawCanvasRichTextMask', () => {
  // The mask path is a no-op stub on the Canvas backend — masking is handled uniformly
  // through pushCanvasClipContours (the clip hooks), not through per-kind draw-mask functions.
  it('does not throw', () => {
    const state = makeState();
    const node = ((created) => {
      Object.assign(created.data, { text: 'hello' });
      return created;
    })(createRichText());
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    expect(() => drawCanvasRichTextMask(state, renderProxy)).not.toThrow();
  });
});

describe('registerCanvasTextInputOverlay', () => {
  it('invokes the registered overlay only for a RichText with an input slot', () => {
    const overlay = vi.fn();
    registerCanvasTextInputOverlay(overlay);
    const state = makeState();

    const plain = ((created) => {
      Object.assign(created.data, { text: 'x' });
      return created;
    })(createRichText());
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, plain));
    expect(overlay).not.toHaveBeenCalled();

    const editable = ((created) => {
      Object.assign(created.data, { text: 'x' });
      return created;
    })(createRichText());
    enableTextInput(editable);
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, editable));
    expect(overlay).toHaveBeenCalled();
  });
});

// A bordered, backgrounded field with tabbed, letter-spaced text: the paint steps the renderer takes.
function createPaintedField(): ReturnType<typeof createRichText> {
  const field = createRichText();
  field.data.text = 'ab\tcd';
  field.data.width = 120;
  field.data.height = 30;
  field.data.background = true;
  field.data.backgroundColor = 0x00ff00ff;
  field.data.border = true;
  field.data.borderColor = 0x0000ffff;
  field.data.defaultTextFormat = { color: 0xff0000ff, letterSpacing: 2, size: 14, tabStops: [40] };
  return field;
}

// A canvas host whose one offscreen surface draws on a fresh jsdom canvas of the given extent.
function createPixelCanvasCapability(
  width: number,
  height: number,
): { canvas: HostCanvasCapability; context: CanvasRenderingContext2D } {
  const element = document.createElement('canvas');
  element.width = width;
  element.height = height;
  const context = element.getContext('2d')!;
  const surface = { context } as unknown as CanvasSurface;
  const canvas = {
    acquire: vi.fn(),
    create: vi.fn(),
    createSurface: vi.fn(() => surface),
    destroySurface: vi.fn(),
    release: vi.fn(),
  } as unknown as HostCanvasCapability;
  return { canvas, context };
}

// Records the paint calls a rich text draw makes on `context`, with their arguments and fill state.
function recordCanvasRichTextPaint(context: CanvasRenderingContext2D): unknown[] {
  const calls: unknown[] = [];
  const target = context as unknown as Record<string, (...args: unknown[]) => unknown>;
  for (const name of ['fillRect', 'strokeRect', 'fillText', 'rect', 'clip']) {
    const original = target[name];
    // An own property on this one context, so a second recorded context never wraps the first's.
    target[name] = (...args: unknown[]) => {
      calls.push([name, ...args, context.fillStyle, context.font]);
      return original.apply(context, args);
    };
  }
  return calls;
}
