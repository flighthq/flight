import { registerNodeRenderer } from '@flighthq/render/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createRichText, getRichTextRuntime, getTextLayoutResult, RichTextKind } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import { enableTextInput } from '@flighthq/textinput/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';

import { createDomRenderState, getDomRenderStateRuntime } from './domRenderState.ts';
import {
  domRichTextRenderer,
  drawDomRichText,
  drawDomRichTextMask,
  initializeDomRichTextData,
  registerDomTextInputOverlay,
} from './domRichText.ts';
// computeTextLayout stays real; the spy records the parameters each backend passes it.
vi.mock('@flighthq/textlayout/contract', async (importOriginal) => {
  const actual = await importOriginal<typeof TextLayoutContract>();
  return { ...actual, computeTextLayout: vi.fn(actual.computeTextLayout) };
});

function makeState() {
  const container = document.createElement('div');
  const state = createDomRenderState(container);
  registerNodeRenderer(state, RichTextKind, domRichTextRenderer);
  return state;
}

function drawGetEl(state: ReturnType<typeof makeState>, drawFn: () => void): HTMLElement | null {
  getDomRenderStateRuntime(state).domCurrentElement = null;
  drawFn();
  return getDomRenderStateRuntime(state).domCurrentElement;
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

describe('domRichTextRenderer', () => {
  it('has submit, and createData', () => {
    expect(typeof domRichTextRenderer.submit).toBe('function');
    expect(typeof domRichTextRenderer.createData).toBe('function');
  });
});

describe('drawDomRichText', () => {
  it('measures the letter spacing CSS draws where the measuring context cannot apply it', () => {
    const lineWidth = (): number => {
      const state = makeState();
      const node = createRichText();
      node.data.text = 'ab';
      node.data.defaultTextFormat = { letterSpacing: 10 };
      node.data.textFormat = { letterSpacing: 10 };
      drawDomRichText(state, getOrCreateRenderProxy2D(state, node));
      return getTextLayoutResult(getRichTextRuntime(node) as unknown as Parameters<typeof getTextLayoutResult>[0])
        .lineWidths[0];
    };
    // The mock context measures "ab" without spacing. CSS draws 10 px after each of the two code points,
    // so the measurement carries 20 px, and the line's ink drops the trailing 10.
    const glyphs = document.createElement('canvas').getContext('2d')!.measureText('ab').width;
    expect(withoutCanvasTextFormat(['letterSpacing'], lineWidth)).toBe(glyphs + 10);
  });

  it('passes the node wrapped trailing whitespace to layout', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'aaaa bbbb';
    node.data.wordWrap = true;
    node.data.wrappedTrailingWhitespace = 'preserve';
    vi.mocked(computeTextLayout).mockClear();
    drawDomRichText(state, getOrCreateRenderProxy2D(state, node));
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
    expect(() => drawDomRichText(state, renderProxy)).not.toThrow();
  });

  it('produces a div even when text is empty', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = '';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomRichText(state, renderProxy));

    expect(el).not.toBeNull();
  });

  it('clears innerHtml when text is empty', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    drawDomRichText(state, renderProxy);

    node.data.text = '';
    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy));

    expect(div!.innerHTML).toBe('');
  });

  it('produces a div when text is non-empty', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomRichText(state, renderProxy));

    expect(el).not.toBeNull();
    expect(el!.tagName).toBe('DIV');
  });

  it('sets div width and height from source data', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hello';
    node.data.width = 200;
    node.data.height = 100;
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.style.width).toBe('200px');
    expect(div.style.height).toBe('100px');
  });

  it('includes the text content in innerHtml', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'world';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.innerHTML).toContain('world');
  });

  it('renders resolved multi-format spans', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'BoldGreen';
    node.data.textFormatRanges = [
      createTextFormatRange({ bold: true }, 0, 4),
      createTextFormatRange({ color: 0x00ff00ff }, 4, 9),
    ];
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.innerHTML).toContain('Bold');
    expect(div.innerHTML).toContain('Green');
    expect(div.innerHTML).toContain('bold');
    expect(div.innerHTML).toContain('rgba(0,255,0,1)');
  });

  it('gives each run its own letter spacing, resetting it for a run that sets none', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ letterSpacing: 4 }, 0, 4), createTextFormatRange({}, 4, 10)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    const runs = Array.from(div.children as HTMLCollectionOf<HTMLElement>).filter((child) => child.textContent !== '');
    expect(runs.map((run) => run.style.letterSpacing)).toEqual(['4px', '0px']);
  });
  it('gives each run its own kerning, restoring it for a run that sets none', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'widenarrow';
    node.data.textFormatRanges = [createTextFormatRange({ kerning: false }, 0, 4), createTextFormatRange({}, 4, 10)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    const runs = Array.from(div.children as HTMLCollectionOf<HTMLElement>).filter((child) => child.textContent !== '');
    expect(runs.map((run) => run.style.fontKerning)).toEqual(['none', 'normal']);
  });

  it('draws a bullet as the bullet character', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'item';
    node.data.textFormatRanges = [createTextFormatRange({ bullet: true }, 0, 4)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.textContent).toBe('\u2022item');
  });

  it('emits packed run alpha in the CSS color', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'alpha';
    node.data.textFormatRanges = [createTextFormatRange({ color: 0x00ff0080 }, 0, 5)];
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;

    expect(div.innerHTML).toContain('rgba(0,255,0,0.5019607843137255)');
  });

  it('renders an uninterrupted underline like the raster text backends', () => {
    const state = makeState();
    const node = ((created) => {
      Object.assign(created.data, {
        text: 'underlined',
        textFormatRanges: [createTextFormatRange({ underline: true }, 0, 10)],
      });
      return created;
    })(createRichText());

    const div = drawGetEl(state, () => drawDomRichText(state, getOrCreateRenderProxy2D(state, node)))!;

    expect(div.innerHTML).toContain('text-decoration:underline');
    expect(div.innerHTML).toContain('text-decoration-skip-ink:none');
  });

  it('positions a text run from the CSS baseline measured for its emitted font', () => {
    const state = makeState();
    const fontSize = 37;
    const cssAscentRatio = 0.75;
    const node = ((created) => {
      Object.assign(created.data, {
        defaultTextFormat: { font: 'flight-baseline-probe', size: fontSize },
        text: 'baseline',
      });
      return created;
    })(createRichText());
    const measure = vi
      .spyOn(HTMLElement.prototype, 'getBoundingClientRect')
      .mockImplementation(function (this: HTMLElement): DOMRect {
        const parentFont = this.parentElement?.style.font ?? '';
        const measuredFontSize = Number.parseFloat(/([\d.]+)px/.exec(parentFont)?.[1] ?? '0');
        const top = this.style.verticalAlign === 'baseline' ? measuredFontSize * cssAscentRatio : 0;
        return new DOMRect(0, top, 0, 0);
      });

    try {
      const div = drawGetEl(state, () => drawDomRichText(state, getOrCreateRenderProxy2D(state, node)))!;
      const run = div.firstElementChild as HTMLElement;
      const group = getTextLayoutResult(getRichTextRuntime(node)).groups[0];
      const expectedTop = group.offsetY + group.ascent - fontSize * cssAscentRatio;

      expect(Number.parseFloat(run.style.top)).toBeCloseTo(expectedTop);
    } finally {
      measure.mockRestore();
    }
  });

  it('sets backgroundColor when background is enabled', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hi';
    node.data.background = true;
    node.data.backgroundColor = 0xff0000;
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.style.backgroundColor).not.toBe('');
  });

  it('clears backgroundColor when background is disabled', () => {
    const state = makeState();
    const node = createRichText();
    node.data.text = 'hi';
    node.data.background = false;
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomRichText(state, renderProxy))!;
    expect(div.style.backgroundColor).toBe('');
  });
});

describe('drawDomRichTextMask', () => {
  it('does not throw and produces a DOM element', () => {
    const state = makeState();
    const node = ((created) => {
      Object.assign(created.data, { text: 'mask text' });
      return created;
    })(createRichText());
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const el = drawGetEl(state, () => drawDomRichTextMask(state, renderProxy));
    expect(el).not.toBeNull();
  });
});

describe('initializeDomRichTextData', () => {
  it('is the construction initializer of createDomRichTextData', () => {
    expect(typeof initializeDomRichTextData).toBe('function');
  });
});
describe('registerDomTextInputOverlay', () => {
  it('invokes the registered overlay only for a RichText with an input slot', () => {
    const overlay = vi.fn();
    registerDomTextInputOverlay(overlay);
    const state = makeState();

    const plain = ((created) => {
      Object.assign(created.data, { text: 'x' });
      return created;
    })(createRichText());
    drawDomRichText(state, getOrCreateRenderProxy2D(state, plain));
    expect(overlay).not.toHaveBeenCalled();

    const editable = ((created) => {
      Object.assign(created.data, { text: 'x' });
      return created;
    })(createRichText());
    enableTextInput(editable);
    drawDomRichText(state, getOrCreateRenderProxy2D(state, editable));
    expect(overlay).toHaveBeenCalled();
  });
});
