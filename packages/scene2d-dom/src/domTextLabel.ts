import { computeRgbaCssString } from '@flighthq/color/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import {
  computeCanvasTextLetterSpacingFallback,
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
  explainCanvasTextFormatSupport,
  getTextLabelRuntime,
  getTextLayoutResult,
} from '@flighthq/text/contract';
import type { TextLabel, TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import { computeTextLayout, computeTextLayoutGroupRuns } from '@flighthq/textlayout/contract';
import type { TextLayoutGroupRun } from '@flighthq/textlayout/contract';

import type { DomRenderState } from './contract.scene2d-dom-types.ts';
import { applyDomStyle, prepareDomElement, setDomRendererElement } from './domStyle.ts';
import { escapeDomHtmlString } from './domTextHelpers.ts';

interface DomTextData extends RendererData {
  div: HTMLDivElement | null;
}

function createDomTextData(_state: RenderState, _source: NodeAny): DomTextData {
  const out = allocateEntity<DomTextData>();
  initializeDomTextData(out);
  return out;
}

let _measureCtx: CanvasRenderingContext2D | null = null;

function getMeasureCtx(): CanvasRenderingContext2D | null {
  if (_measureCtx === null) {
    _measureCtx = document.createElement('canvas').getContext('2d');
  }
  return _measureCtx;
}

export function drawDomTextLabel(state: DomRenderState, renderProxy: RenderProxy2D): void {
  const data = renderProxy.rendererData as DomTextData | null;
  if (data === null) return;

  const source = renderProxy.source as TextLabel;
  const { text, textFormat } = source.data;
  if (text.length === 0) return;

  const ctx = getMeasureCtx();
  if (ctx === null) return;

  if (data.div === null) {
    data.div = document.createElement('div');
    prepareDomElement(data.div);
    data.div.style.overflow = 'hidden';
  }

  const support = explainCanvasTextFormatSupport(ctx);
  const measure = (t: string, format: TextFormat): number => {
    ctx.font = computeTextFormatFontString(format);
    ctx.letterSpacing = computeTextFormatLetterSpacingString(format);
    ctx.fontKerning = computeTextFormatFontKerningString(format);
    // CSS draws the spacing even where this measuring context cannot apply it.
    return ctx.measureText(t).width + computeCanvasTextLetterSpacingFallback(t, format, support);
  };

  const result = getTextLayoutResult(getTextLabelRuntime(source) as TextLabelRuntime);
  computeTextLayout(result, {
    text,
    formatRanges: [createTextFormatRange(textFormat, 0, text.length)],
    width: source.data.width,
    height: source.data.height,
    measure,
    verticalAlign: source.data.autoSize === 'none' ? source.data.verticalAlign : 'top',
    wrappedTrailingWhitespace: source.data.wrappedTrailingWhitespace,
  });

  let divWidth = 0;
  for (const group of result.groups) {
    const right = group.offsetX + group.width;
    if (right > divWidth) divWidth = right;
  }
  data.div.style.width = `${divWidth}px`;
  data.div.style.height = `${result.textHeight}px`;

  let html = '';
  for (const group of result.groups) {
    const fmt = group.format;
    const x = group.offsetX;
    const y = group.offsetY;

    let style = `position:absolute;top:${y}px;font:${computeTextFormatFontString(fmt)};`;
    style += `letter-spacing:${computeTextFormatLetterSpacingString(fmt)};font-kerning:${computeTextFormatFontKerningString(fmt)};`;
    style += `color:${computeRgbaCssString(fmt.color ?? 0x000000ff)};white-space:nowrap;`;
    if (fmt.underline) style += 'text-decoration:underline;';

    // One div per tab-free run at its layout x, so text after a tab sits on the layout's tab stop;
    // HTML would otherwise collapse the tab to a space.
    const runCount = computeTextLayoutGroupRuns(_groupRuns, text, group);
    for (let r = 0; r < runCount; r++) {
      const run = _groupRuns[r];
      const slice = escapeDomHtmlString(text.substring(run.start, run.end));
      html += `<div style="left:${x + run.x}px;${style}">${slice}</div>`;
    }
  }

  data.div.innerHTML = html;

  applyDomStyle(state, data.div, renderProxy);
  setDomRendererElement(state, data.div);
}

export function initializeDomTextData(out: EntityConstruction<DomTextData>): void {
  out.div = null;
}

export const domTextLabelRenderer: Scene2DRenderer = {
  createData: createDomTextData,
  submit: drawDomTextLabel,
};

const _groupRuns: TextLayoutGroupRun[] = [];
