import { computeRgbaCssString } from '@flighthq/color/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import {
  computeCanvasTextLetterSpacingFallback,
  computeRichTextContent,
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
  explainCanvasTextFormatSupport,
  getRichTextContent,
  getRichTextPasswordCharacter,
  getRichTextRuntime,
  getRichTextScrollYOffset,
  getTextLayoutResult,
} from '@flighthq/text/contract';
import type { RichText, RichTextRuntime, TextLabelRuntime } from '@flighthq/text/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import {
  computeTextBoundsHeight,
  computeTextBoundsWidth,
  computeTextLayout,
  computeTextLayoutGroupRuns,
  getRichTextSelectionRectangles,
} from '@flighthq/textlayout/contract';
import type { TextLayoutGroupRun } from '@flighthq/textlayout/contract';

import type { DomRenderState, DomTextInputOverlay } from './contract.scene2d-dom-types.ts';
import { getDomFontAscentCached, setDomFontAscentCached } from './domFontSource.ts';
import { applyDomStyle, prepareDomElement, setDomRendererElement } from './domStyle.ts';
import { escapeDomHtmlString } from './domTextHelpers.ts';

interface DomRichTextData extends RendererData {
  div: HTMLDivElement | null;
}

function createDomRichTextData(_state: RenderState, _source: NodeAny): DomRichTextData {
  const out = allocateEntity<DomRichTextData>();
  initializeDomRichTextData(out);
  return out;
}

let _measureCtx: CanvasRenderingContext2D | null = null;

function getMeasureCtx(): CanvasRenderingContext2D | null {
  if (_measureCtx === null) {
    _measureCtx = document.createElement('canvas').getContext('2d');
  }
  return _measureCtx;
}

export function drawDomRichText(state: DomRenderState, renderProxy: RenderProxy2D): void {
  drawDomRichTextField(state, renderProxy);
  // The editable-input overlay (caret/selection) appends into the field div and must run even when the
  // text is empty, so it is invoked after the field, keyed off the input slot. registerDomTextInputOverlay
  // (enableDomTextInput) installs it; a static RichText leaves the slot null and pulls no text-input code.
  if (_domTextInputOverlay !== null && getRichTextRuntime(renderProxy.source as RichText).input !== null) {
    _domTextInputOverlay(state, renderProxy);
  }
}

export function drawDomRichTextMask(state: DomRenderState, renderProxy: RenderProxy2D): void {
  drawDomRichText(state, renderProxy);
}

export function initializeDomRichTextData(out: EntityConstruction<DomRichTextData>): void {
  out.div = null;
}

function drawDomRichTextField(state: DomRenderState, renderProxy: RenderProxy2D): void {
  const data = renderProxy.rendererData as DomRichTextData | null;
  if (data === null) return;

  const source = renderProxy.source as RichText;
  const { background, backgroundColor, border, borderColor, wordWrap, multiline, scrollH, scrollV } = source.data;

  if (data.div === null) {
    data.div = document.createElement('div');
    prepareDomElement(data.div);
    data.div.style.overflow = 'hidden';
  }

  const richTextRuntime = getRichTextRuntime(source) as RichTextRuntime;
  const content = getRichTextContent(richTextRuntime);
  computeRichTextContent(content, source.data, getRichTextPasswordCharacter(source) ?? undefined);
  const { text } = content;

  const ctx = getMeasureCtx();
  if (ctx === null) return;

  const support = explainCanvasTextFormatSupport(ctx);
  const measure = (t: string, fmt: TextFormat): number => {
    ctx.font = computeTextFormatFontString(fmt);
    ctx.letterSpacing = computeTextFormatLetterSpacingString(fmt);
    ctx.fontKerning = computeTextFormatFontKerningString(fmt);
    // CSS draws the spacing even where this measuring context cannot apply it.
    return ctx.measureText(t).width + computeCanvasTextLetterSpacingFallback(t, fmt, support);
  };

  const result = getTextLayoutResult(richTextRuntime as TextLabelRuntime);
  computeTextLayout(result, {
    text,
    formatRanges: content.formatRanges,
    width: wordWrap ? source.data.width : 10000,
    height: source.data.height,
    measure,
    multiline,
    verticalAlign: source.data.autoSize === 'none' ? source.data.verticalAlign : 'top',
    wordWrap,
    wrappedTrailingWhitespace: source.data.wrappedTrailingWhitespace,
  });
  const fieldW = computeTextBoundsWidth(source.data, result);
  const fieldH = computeTextBoundsHeight(source.data, result);
  const div = data.div;
  div.style.width = `${fieldW}px`;
  div.style.height = `${fieldH}px`;
  div.style.backgroundColor = background ? computeRgbaCssString(backgroundColor) : '';
  div.style.border = border ? `1px solid ${computeRgbaCssString(borderColor)}` : '';

  if (text.length === 0) {
    div.innerHTML = '';
    applyDomStyle(state, div, renderProxy);
    setDomRendererElement(state, div);
    return;
  }

  const firstVisibleLine = scrollV - 1;
  const scrollYOffset = firstVisibleLine > 0 ? getRichTextScrollYOffset(result.lineHeights, firstVisibleLine) : 0;
  const scrollXOffset = scrollH;

  let html = '';

  if (source.data.selectable && richTextRuntime.selectionBeginIndex !== richTextRuntime.selectionEndIndex) {
    getRichTextSelectionRectangles(
      _richTextSelectionRectangles,
      richTextRuntime.selectionBeginIndex,
      richTextRuntime.selectionEndIndex,
      result,
    );
    for (const rectangle of _richTextSelectionRectangles) {
      html += `<div style="position:absolute;left:${rectangle.x - scrollXOffset}px;top:${rectangle.y - scrollYOffset}px;width:${rectangle.width}px;height:${rectangle.height}px;background:${DOM_SELECTION_COLOR};opacity:${DOM_SELECTION_ALPHA};pointer-events:none;"></div>`;
    }
  }

  const bulletLines = new Set<number>();
  for (const group of result.groups) {
    if (group.lineIndex < firstVisibleLine) continue;

    const fmt = group.format;
    const x = group.offsetX - scrollXOffset;
    const fontStr = computeTextFormatFontString(fmt);
    // Align the CSS alphabetic baseline with canvas: canvas draws at offsetY + group.ascent
    // (alphabetic baseline). CSS places the baseline at top + fontBoundingBoxAscent, so we
    // shift the div top so the two positions coincide.
    const fontAscent = getDomFontAscent(ctx, fontStr);
    const y = group.offsetY + group.ascent - fontAscent - scrollYOffset;

    if (fmt.bullet && !bulletLines.has(group.lineIndex)) {
      bulletLines.add(group.lineIndex);
      const bulletSize = fmt.size ?? 12;
      const bulletX = x - bulletSize * 0.7 - DOM_BULLET_GAP;
      const bulletStyle = `position:absolute;left:${bulletX}px;top:${y}px;font:${fontStr};line-height:1;color:${computeRgbaCssString(fmt.color ?? source.data.textColor)};white-space:nowrap;`;
      html += `<div style="${bulletStyle}">•</div>`;
    }

    let style = `position:absolute;top:${y}px;font:${fontStr};letter-spacing:${computeTextFormatLetterSpacingString(fmt)};font-kerning:${computeTextFormatFontKerningString(fmt)};line-height:1;`;
    style += `color:${computeRgbaCssString(fmt.color ?? source.data.textColor)};white-space:nowrap;`;
    if (fmt.underline || fmt.strikethrough) {
      const decorations = [];
      if (fmt.underline) decorations.push('underline');
      if (fmt.strikethrough) decorations.push('line-through');
      style += `text-decoration:${decorations.join(' ')};`;
      // Flight's raster text backends draw one uninterrupted decoration stroke for the formatted run.
      // Disable CSS's default skip-ink gaps so DOM has the same observable underline geometry.
      if (fmt.underline) style += 'text-decoration-skip-ink:none;';
    }

    switch (fmt.align) {
      case 'center':
        style += 'text-align:center;';
        break;
      case 'right':
        style += 'text-align:right;';
        break;
      case 'justify':
        style += 'text-align:justify;';
        break;
    }

    if (fmt.leftMargin != null) style += `padding-left:${fmt.leftMargin}px;`;
    if (fmt.rightMargin != null) style += `padding-right:${fmt.rightMargin}px;`;
    if (fmt.indent != null) style += `text-indent:${fmt.indent}px;`;

    // One div per tab-free run at its layout x, so text after a tab sits on the layout's tab stop;
    // HTML would otherwise collapse the tab to a space.
    const runCount = computeTextLayoutGroupRuns(_groupRuns, text, group);
    for (let r = 0; r < runCount; r++) {
      const run = _groupRuns[r];
      const slice = escapeDomHtmlString(text.substring(run.start, run.end));
      html += `<div style="left:${x + run.x}px;${style}">${slice}</div>`;
    }
  }

  div.innerHTML = html;

  applyDomStyle(state, div, renderProxy);
  setDomRendererElement(state, div);
}

const DOM_BULLET_GAP = 4;

function getDomFontAscent(ctx: CanvasRenderingContext2D, font: string): number {
  const cached = getDomFontAscentCached(font);
  if (cached !== undefined) return cached;
  // Measure the CSS alphabetic baseline directly: a zero-height inline-block with
  // vertical-align:baseline sits with its top edge exactly on the line's baseline.
  // getBoundingClientRect() gives the exact pixel distance CSS uses, with no
  // inference from canvas metrics. Falls back to canvas measurement in non-browser env.
  const ascent =
    typeof document !== 'undefined' && document.body ? probeCssFontAscent(font) : canvasFontAscentFallback(ctx, font);
  setDomFontAscentCached(font, ascent);
  return ascent;
}

function probeCssFontAscent(font: string): number {
  const container = document.createElement('div');
  container.style.cssText = `font:${font};line-height:1;position:fixed;top:0;left:0;visibility:hidden;pointer-events:none;white-space:nowrap`;
  const probe = document.createElement('span');
  probe.style.cssText = 'display:inline-block;height:0;vertical-align:baseline';
  container.appendChild(document.createTextNode('H'));
  container.appendChild(probe);
  document.body.appendChild(container);
  const containerTop = container.getBoundingClientRect().top;
  const probeTop = probe.getBoundingClientRect().top;
  document.body.removeChild(container);
  return probeTop - containerTop;
}

function canvasFontAscentFallback(ctx: CanvasRenderingContext2D, font: string): number {
  ctx.font = font;
  const metrics = ctx.measureText('H');
  const sizeMatch = /(\d+(?:\.\d+)?)px/.exec(font);
  const size = sizeMatch ? parseFloat(sizeMatch[1]) : 12;
  return metrics.fontBoundingBoxAscent ?? size * 0.85;
}
const DOM_SELECTION_ALPHA = 0.35;
const DOM_SELECTION_COLOR = '#0078d7';
const _richTextSelectionRectangles: { height: number; lineIndex: number; width: number; x: number; y: number }[] = [];
let _domTextInputOverlay: DomTextInputOverlay | null = null;

export function registerDomTextInputOverlay(overlay: DomTextInputOverlay): void {
  _domTextInputOverlay = overlay;
}

export const domRichTextRenderer: Scene2DRenderer = {
  createData: createDomRichTextData,
  submit: drawDomRichText,
};

const _groupRuns: TextLayoutGroupRun[] = [];
