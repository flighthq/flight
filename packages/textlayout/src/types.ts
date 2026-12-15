import type { EntityRaw, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';
import type { TextFormat, TextFormatRangeRaw } from '@flighthq/textformat/contract';
import type { TextDirection, TextFontMetricsFunction, TextMeasureFunction } from '@flighthq/textshaper/contract';

export interface RichTextContent extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  formatRanges: TextFormatRangeRaw[];
  text: string;
}

export const TextAutoSize = {
  Center: 'center',
  Left: 'left',
  None: 'none',
  Right: 'right',
} as const;

export type TextAutoSize = (typeof TextAutoSize)[keyof typeof TextAutoSize];

export type TextBoundsSpec = Readonly<{
  autoSize: TextAutoSize;
  height: number;
  width: number;
  wordWrap?: boolean;
}>;

export const TextJustification = {
  InterCharacter: 'interCharacter',
  InterWord: 'interWord',
  None: 'none',
} as const;

export type TextJustification = (typeof TextJustification)[keyof typeof TextJustification];

export interface TextLayoutGroup extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  ascent: number;
  descent: number;
  endIndex: number;
  format: TextFormat;
  height: number;
  leading: number;
  lineIndex: number;
  offsetX: number;
  offsetY: number;
  /** Per-character advance widths in pixels. */
  positions: number[];
  startIndex: number;
  width: number;
}

// One tab-free stretch of a layout group: UTF-16 indices [start, end) into the laid-out text, and its x
// offset from the group origin in pixels, summed from the group's own advances.
export interface TextLayoutGroupRun {
  end: number;
  start: number;
  x: number;
}

export interface TextLayoutParams {
  autoSize?: TextAutoSize;
  border?: boolean;
  /** Base writing direction; resolves the `start`/`end` alignment aliases. */
  direction?: TextDirection;
  /**
   * The host font's vertical metrics, usually a host text shaper's `getFontMetrics`. Line ascent and
   * descent come from it when it reads the face, and from the format size when it is absent or null.
   */
  fontMetrics?: TextFontMetricsFunction;
  formatRanges: readonly TextFormatRangeRaw[];
  height: number;
  /** Inter-word/inter-character distribution mode for justified lines. */
  justification?: TextJustification;
  /** Maximum line count before truncation; -1 means unlimited. */
  maxLines?: number;
  measure: TextMeasureFunction;
  multiline?: boolean;
  text: string;
  /** Character appended to the final line when truncated by maxLines. */
  truncationCharacter?: string;
  verticalAlign?: TextVerticalAlign;
  width: number;
  wordWrap?: boolean;
  /**
   * What spaces at an automatic wrap do: hang past the wrap edge (the default) or stay on the line
   * and count toward its width. A line ended by an explicit break is unaffected.
   */
  wrappedTrailingWhitespace?: TextWrappedTrailingWhitespace;
}

export interface TextLayoutResult extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  groups: TextLayoutGroup[];
  lineAscents: number[];
  lineDescents: number[];
  lineHeights: number[];
  lineLeadings: number[];
  lineWidths: number[];
  numLines: number;
  textHeight: number;
  textWidth: number;
}

export interface TextLineMetrics {
  ascent: number;
  descent: number;
  height: number;
  leading: number;
  width: number;
  x: number;
}

export interface TextMetrics extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  height: number;
  numLines: number;
  width: number;
}

export interface TextSelectionRectangle {
  height: number;
  lineIndex: number;
  width: number;
  x: number;
  y: number;
}

export const TextVerticalAlign = {
  Bottom: 'bottom',
  Middle: 'middle',
  Top: 'top',
} as const;

export type TextVerticalAlign = (typeof TextVerticalAlign)[keyof typeof TextVerticalAlign];

/**
 * The spaces before an automatic wrap: `hang` lets them hang past the wrap edge, out of the line's
 * width, alignment and justification, as CSS does; `preserve` keeps them on the line as ordinary
 * advances, so the line measures and aligns with them.
 */
export const TextWrappedTrailingWhitespace = {
  Hang: 'hang',
  Preserve: 'preserve',
} as const;

export type TextWrappedTrailingWhitespace =
  (typeof TextWrappedTrailingWhitespace)[keyof typeof TextWrappedTrailingWhitespace];
