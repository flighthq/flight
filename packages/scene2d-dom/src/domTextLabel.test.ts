import { registerNodeRenderer } from '@flighthq/render/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createTextLabel, TextLabelKind } from '@flighthq/text/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';

import { createDomRenderState, getDomRenderStateRuntime } from './domRenderState.ts';
import { domTextLabelRenderer, drawDomTextLabel, initializeDomTextData } from './domTextLabel.ts';

// computeTextLayout stays real; the spy records the parameters each backend passes it.
vi.mock('@flighthq/textlayout/contract', async (importOriginal) => {
  const actual = await importOriginal<typeof TextLayoutContract>();
  return { ...actual, computeTextLayout: vi.fn(actual.computeTextLayout) };
});

function makeState() {
  const container = document.createElement('div');
  const state = createDomRenderState(container);
  registerNodeRenderer(state, TextLabelKind, domTextLabelRenderer);
  return state;
}

function drawGetEl(state: ReturnType<typeof makeState>, drawFn: () => void): HTMLElement | null {
  getDomRenderStateRuntime(state).domCurrentElement = null;
  drawFn();
  return getDomRenderStateRuntime(state).domCurrentElement;
}

describe('domTextLabelRenderer', () => {
  it('has submit, and createData', () => {
    expect(typeof domTextLabelRenderer.submit).toBe('function');
    expect(typeof domTextLabelRenderer.createData).toBe('function');
  });
});

describe('drawDomTextLabel', () => {
  it('places text after a tab at the layout tab stop', () => {
    const state = makeState();
    vi.spyOn(CanvasRenderingContext2D.prototype, 'measureText').mockImplementation(
      (t: string) => ({ width: t.length * 7 }) as TextMetrics,
    );
    const node = createTextLabel();
    node.data.text = 'ab\tcd';
    node.data.textFormat = { tabStops: [40] };
    const el = drawGetEl(state, () => drawDomTextLabel(state, getOrCreateRenderProxy2D(state, node)));
    const runs = Array.from(el!.querySelectorAll('div')).filter((div) => div.children.length === 0);
    expect(runs.map((div) => [div.textContent, div.style.left])).toEqual([
      ['ab', '2px'],
      ['cd', '40px'],
    ]);
    vi.restoreAllMocks();
  });

  it('passes the label wrapped trailing whitespace to layout', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'aaaa bbbb';
    node.data.wrappedTrailingWhitespace = 'preserve';
    vi.mocked(computeTextLayout).mockClear();
    drawDomTextLabel(state, getOrCreateRenderProxy2D(state, node));
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wrappedTrailingWhitespace: 'preserve' }),
    );
  });

  it('does not throw when text is empty', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = '';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    expect(() => drawDomTextLabel(state, renderProxy)).not.toThrow();
  });

  it('produces no element when text is empty', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = '';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomTextLabel(state, renderProxy));

    expect(el).toBeNull();
  });

  it('produces a div when text is non-empty', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomTextLabel(state, renderProxy));

    expect(el).not.toBeNull();
    expect(el!.tagName).toBe('DIV');
  });

  it('gives the run the letter spacing layout measured', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'spaced';
    node.data.textFormat = { letterSpacing: 3 };
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomTextLabel(state, renderProxy))!;
    const run = el.querySelector('div') as HTMLElement;
    expect(run.style.letterSpacing).toBe('3px');
  });
  it('gives the run the kerning layout measured', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'spaced';
    node.data.textFormat = { kerning: false };
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const el = drawGetEl(state, () => drawDomTextLabel(state, renderProxy))!;
    const run = el.querySelector('div') as HTMLElement;
    expect(run.style.fontKerning).toBe('none');
  });

  it('sets overflow:hidden on the div', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomTextLabel(state, renderProxy))!;
    expect(div.style.overflow).toBe('hidden');
  });

  it('includes the text content in innerHtml', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'world';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomTextLabel(state, renderProxy))!;
    expect(div.innerHTML).toContain('world');
  });

  it('emits packed run alpha in the CSS color', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'alpha';
    node.data.textFormat = { color: 0xff000080 };
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const div = drawGetEl(state, () => drawDomTextLabel(state, renderProxy))!;

    expect(div.innerHTML).toContain('rgba(255,0,0,0.5019607843137255)');
  });

  it('reuses the same div across multiple draws', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);

    const firstDiv = drawGetEl(state, () => drawDomTextLabel(state, renderProxy));
    const secondDiv = drawGetEl(state, () => drawDomTextLabel(state, renderProxy));

    expect(firstDiv).toBe(secondDiv);
  });
});
describe('initializeDomTextData', () => {
  it('is the construction initializer of createDomTextData', () => {
    expect(typeof initializeDomTextData).toBe('function');
  });
});
