export { createRichTextContent, initializeRichTextContent } from './richTextContent.ts';
export {
  computeRichTextCharIndexAtPoint,
  computeRichTextLineMetrics,
  getRichTextCharBoundaries,
  getRichTextFirstCharInParagraph,
  getRichTextLineIndexAtPoint,
  getRichTextLineIndexOfChar,
  getRichTextLineLength,
  getRichTextLineOffset,
  getRichTextLineText,
  getRichTextLinkAtPoint,
  getRichTextParagraphLength,
  getRichTextSelectionRectangles,
} from './richTextQuery.ts';
export {
  TEXT_BOUNDS_GUTTER,
  computeTextBoundsHeight,
  computeTextBoundsOffsetX,
  computeTextBoundsRectangle,
  computeTextBoundsWidth,
} from './textBounds.ts';
export {
  TEXT_LAYOUT_GUTTER,
  computeTextLayout,
  createTextLayoutResult,
  initializeTextLayoutResult,
  isTextLayoutTruncated,
} from './textLayout.ts';
export { computeTextLayoutGroupRuns, createTextLayoutGroup, initializeTextLayoutGroup } from './textLayoutGroup.ts';
export { getTextLayoutMeasureProvider, setTextLayoutMeasureProvider } from './textLayoutMeasure.ts';
export { getTextLineBreakIndex, getTextLineBreaks } from './textLineBreaks.ts';
export { createTextMetrics, getTextMetrics, initializeTextMetrics } from './textMetrics.ts';
export {
  getTextAutoSizeString,
  getTextJustificationString,
  getTextVerticalAlignString,
  getTextWrappedTrailingWhitespaceString,
  parseTextAutoSize,
  parseTextJustification,
  parseTextVerticalAlign,
  parseTextWrappedTrailingWhitespace,
} from './typeStrings.ts';
export { TextAutoSize, TextJustification, TextVerticalAlign, TextWrappedTrailingWhitespace } from './types.ts';
export type {
  RichTextContent,
  TextBoundsSpec,
  TextLayoutGroup,
  TextLayoutGroupRun,
  TextLayoutParams,
  TextLayoutResult,
  TextLineMetrics,
  TextMetrics,
  TextSelectionRectangle,
} from './types.ts';
export type {
  TextFormat,
  TextFormatAlign,
  TextFormatListMarker,
  TextFormatRangeRaw,
} from '@flighthq/textformat/contract';
export type {
  HostTextShaperCapability,
  TextDirection,
  TextFontMetricsFunction,
  TextMeasureFunction,
} from '@flighthq/textshaper/contract';
