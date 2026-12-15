import { computeRgbaCssString } from '@flighthq/color/contract';
import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { getNodeLocalContentRevision } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import {
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
  explainCanvasTextFormatSupport,
  getTextLabelRuntime,
  getTextLayoutResult,
  resolveCanvasTextFormatRanges,
} from '@flighthq/text/contract';
import type { TextLabel, TextLabelRuntime } from '@flighthq/text/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import { computeTextLayout, computeTextLayoutGroupRuns } from '@flighthq/textlayout/contract';
import type { TextLayoutGroupRun } from '@flighthq/textlayout/contract';

import { drawCanvasScene2D } from './canvasNode2D.ts';
import { applyCanvasTextRaster } from './canvasTextRaster.ts';
import { setCanvasTransform } from './canvasTransform.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

interface CanvasTextLabelData extends RendererData {
  lastContentId: number;
}

function createCanvasTextLabelData(_state: CanvasRenderState, _source: NodeAny): RendererData {
  const out = allocateEntity<CanvasTextLabelData>();
  initializeCanvasTextLabelData(out);
  return out;
}

export function drawCanvasTextLabel(state: CanvasRenderState, renderProxy: RenderProxy2D): void {
  drawCanvasScene2D(state, renderProxy);

  const source = renderProxy.source as TextLabel;
  const { text, textFormat } = source.data;
  if (text.length === 0) return;

  const context = state.context;
  state.applyBlendMode?.(state, renderProxy.blendMode);
  context.globalAlpha = renderProxy.alpha;
  setCanvasTransform(state, context, renderProxy.transform2D);
  applyCanvasTextRaster(state, {
    antialiasing: source.data.antialiasing,
    fractionalPositioning: source.data.fractionalPositioning,
    hinting: source.data.hinting,
  });

  const version = getNodeLocalContentRevision(source);
  const textData = renderProxy.rendererData as CanvasTextLabelData | null;
  const needsLayout = textData === null || version !== textData.lastContentId;

  const result = getTextLayoutResult(getTextLabelRuntime(source) as TextLabelRuntime);
  if (needsLayout) {
    const measure = (t: string, format: TextFormat): number => {
      context.font = computeTextFormatFontString(format);
      context.letterSpacing = computeTextFormatLetterSpacingString(format);
      context.fontKerning = computeTextFormatFontKerningString(format);
      return context.measureText(t).width;
    };

    computeTextLayout(result, {
      text,
      // Measure what this context draws: see resolveCanvasTextFormatRanges.
      formatRanges: resolveCanvasTextFormatRanges(
        [createTextFormatRange(textFormat, 0, text.length)],
        explainCanvasTextFormatSupport(context),
      ),
      width: source.data.width,
      height: source.data.height,
      measure,
      verticalAlign: source.data.autoSize === 'none' ? source.data.verticalAlign : 'top',
      wrappedTrailingWhitespace: source.data.wrappedTrailingWhitespace,
    });

    if (textData !== null) textData.lastContentId = version;
  }

  context.textBaseline = 'alphabetic';
  context.textAlign = 'start';

  for (const group of result.groups) {
    context.font = computeTextFormatFontString(group.format);
    context.letterSpacing = computeTextFormatLetterSpacingString(group.format);
    context.fontKerning = computeTextFormatFontKerningString(group.format);
    context.fillStyle = computeRgbaCssString(group.format.color ?? 0x000000ff);
    const x = group.offsetX;
    const y = group.offsetY + group.ascent * 0.815;
    // Each tab-free run draws at its layout x, so text after a tab sits on the layout's tab stop.
    const runCount = computeTextLayoutGroupRuns(_groupRuns, text, group);
    for (let r = 0; r < runCount; r++) {
      const run = _groupRuns[r];
      context.fillText(text.substring(run.start, run.end), x + run.x, y);
    }

    if (group.format.underline) {
      const lineY = y + group.descent;
      context.strokeStyle = computeRgbaCssString(group.format.color ?? 0x000000ff);
      context.lineWidth = Math.max(1, (group.format.size ?? 12) / 16);
      context.beginPath();
      context.moveTo(x, lineY);
      context.lineTo(x + group.width, lineY);
      context.stroke();
    }
  }
}

export function initializeCanvasTextLabelData(out: EntityConstruction<CanvasTextLabelData>): void {
  out.lastContentId = -1;
}

export const canvasTextLabelRenderer: Scene2DRenderer = {
  createData: createCanvasTextLabelData,
  submit: drawCanvasTextLabel,
};

const _groupRuns: TextLayoutGroupRun[] = [];
