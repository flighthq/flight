import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createRichText } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import { enableTextInput } from '@flighthq/textinput/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';

import {
  canvasRichTextRenderer,
  drawCanvasRichText,
  drawCanvasRichTextMask,
  registerCanvasTextInputOverlay,
} from './canvasRichText.ts';
import { createCanvasRenderState } from './canvasTestSupport.ts';
// computeTextLayout stays real; the spy records the parameters each backend passes it.
vi.mock('@flighthq/textlayout/contract', async (importOriginal) => {
  const actual = await importOriginal<typeof TextLayoutContract>();
  return { ...actual, computeTextLayout: vi.fn(actual.computeTextLayout) };
});

function makeState() {
  const canvas = document.createElement('canvas');
  canvas.width = 200;
  canvas.height = 200;
  return createCanvasRenderState(canvas);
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
    vi.mocked(computeTextLayout).mockClear();
    drawCanvasRichText(state, getOrCreateRenderProxy2D(state, node));
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wordWrap: true, wrappedTrailingWhitespace: 'preserve' }),
    );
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
