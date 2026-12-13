import type { NonEntityCreateResult } from '@flighthq/entity/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';
import {
  computeTextFormatFontKerningString,
  computeTextFormatFontString,
  computeTextFormatLetterSpacingString,
} from '@flighthq/text/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import type { TextMeasureFunction } from '@flighthq/textshaper/contract';

// Builds a TextMeasureFunction backed by a private offscreen 2D canvas — the measurement battery for
// setTextLayoutMeasureProvider. Register it once during setup
// (setTextLayoutMeasureProvider(createCanvasTextMeasure())) so ensureRichTextLayout can measure text
// for metrics and autoSize bounds outside the render pass. Same canvas measureText the renderers use,
// so the ensured layout matches what gets rasterized.
export function createCanvasTextMeasure(
  surface: Readonly<CanvasSurface>,
): NonEntityCreateResult<TextMeasureFunction, 'type-only'> {
  const context = surface.context;
  return (text: string, format: TextFormat): number => {
    context.font = computeTextFormatFontString(format);
    context.letterSpacing = computeTextFormatLetterSpacingString(format);
    context.fontKerning = computeTextFormatFontKerningString(format);
    return context.measureText(text).width;
  };
}
