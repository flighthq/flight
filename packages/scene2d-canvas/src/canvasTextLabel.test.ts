import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { createTextLabel } from '@flighthq/text/contract';
import { computeTextLayout } from '@flighthq/textlayout/contract';
import type * as TextLayoutContract from '@flighthq/textlayout/contract';

import { createCanvasRenderState } from './canvasTestSupport.ts';
import { canvasTextLabelRenderer, drawCanvasTextLabel, initializeCanvasTextLabelData } from './canvasTextLabel.ts';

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

describe('drawCanvasTextLabel', () => {
  it('draws text after a tab at the layout tab stop', () => {
    const state = makeState();
    vi.spyOn(CanvasRenderingContext2D.prototype, 'measureText').mockImplementation(
      (t: string) => ({ width: t.length * 7 }) as TextMetrics,
    );
    const node = createTextLabel();
    node.data.text = 'ab\tcd';
    node.data.textFormat = { tabStops: [40] };
    const calls: [string, number][] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation((t: string, x: number) => void calls.push([t, x]));
    drawCanvasTextLabel(state, getOrCreateRenderProxy2D(state, node));
    // The gutter places "ab" at 2; the tab advances the pen to the 40 px stop.
    expect(calls).toEqual([
      ['ab', 2],
      ['cd', 40],
    ]);
    vi.restoreAllMocks();
  });

  it('passes the label wrapped trailing whitespace to layout', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'aaaa bbbb';
    node.data.wrappedTrailingWhitespace = 'preserve';
    vi.mocked(computeTextLayout).mockClear();
    drawCanvasTextLabel(state, getOrCreateRenderProxy2D(state, node));
    expect(vi.mocked(computeTextLayout)).toHaveBeenCalledWith(
      expect.anything(),
      expect.objectContaining({ wrappedTrailingWhitespace: 'preserve' }),
    );
  });

  it('creates RendererData with an entity runtime slot', () => {
    const data = canvasTextLabelRenderer.createData!(makeState(), createTextLabel())!;
    expect(EntityRuntimeKey in data).toBe(true);
  });

  it('does not throw when text is empty', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = '';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    expect(() => drawCanvasTextLabel(state, renderProxy)).not.toThrow();
  });

  it('calls fillText when the text field is non-empty', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'hello';
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spy = vi.spyOn(state.context, 'fillText');
    drawCanvasTextLabel(state, renderProxy);
    expect(spy).toHaveBeenCalled();
  });

  it('keeps packed run alpha separate from resolved node alpha for fills and decorations', () => {
    const state = makeState();
    const node = createTextLabel();
    node.alpha = 0.5;
    node.data.text = 'hello';
    node.data.textFormat = { color: 0xff000080, underline: true };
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

    drawCanvasTextLabel(state, renderProxy);

    expect(fills).toEqual([{ alpha: 0.5, style: 'rgba(255, 0, 0, 0.5019607843137255)' }]);
    expect(strokes).toEqual([{ alpha: 0.5, style: 'rgba(255, 0, 0, 0.5019607843137255)' }]);
  });

  it('preserves an explicitly transparent packed run color', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'hidden';
    node.data.textFormat = { color: 0x00000000 };
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const fills: Array<string | CanvasGradient | CanvasPattern> = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => fills.push(state.context.fillStyle));

    drawCanvasTextLabel(state, renderProxy);

    expect(fills).toEqual(['rgba(0, 0, 0, 0)']);
  });

  it('draws with the letter spacing layout measured', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'spaced';
    node.data.textFormat = { letterSpacing: 3 };
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const spacings: string[] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => spacings.push(state.context.letterSpacing));

    drawCanvasTextLabel(state, renderProxy);

    expect(spacings).toEqual(['3px']);
  });
  it('draws with the kerning layout measured', () => {
    const state = makeState();
    const node = createTextLabel();
    node.data.text = 'spaced';
    node.data.textFormat = { kerning: false };
    const renderProxy = getOrCreateRenderProxy2D(state, node);
    const kernings: string[] = [];
    vi.spyOn(state.context, 'fillText').mockImplementation(() => kernings.push(state.context.fontKerning));

    drawCanvasTextLabel(state, renderProxy);

    expect(kernings).toEqual(['none']);
  });
});
describe('initializeCanvasTextLabelData', () => {
  it('is the construction initializer of createCanvasTextLabelData', () => {
    expect(typeof initializeCanvasTextLabelData).toBe('function');
  });
});
