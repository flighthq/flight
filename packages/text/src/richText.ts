import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import { invalidateNodeLocalBounds, invalidateNodeLocalContent } from '@flighthq/node/contract';
import type { BoundsNode, MethodsOf } from '@flighthq/node/contract';
import { createNode2D, createNode2DRuntime, getNode2DRuntime } from '@flighthq/scene2d/contract';
import type { Node2DFields } from '@flighthq/scene2d/contract';
import { createSignal } from '@flighthq/signals/contract';
import { createTextFormatRange, mergeTextFormat } from '@flighthq/textformat/contract';
import type { TextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import {
  computeRichTextCharIndexAtPoint,
  computeRichTextLineMetrics,
  computeTextBoundsRectangle,
  getRichTextLinkAtPoint,
} from '@flighthq/textlayout/contract';
import type {
  RichTextContent,
  TextLayoutParams,
  TextLayoutResult,
  TextLineMetrics,
  TextMeasureFunction,
  TextVerticalAlign,
  TextWrappedTrailingWhitespace,
} from '@flighthq/textlayout/contract';

import { computeRichTextContent, getRichTextContent } from './richTextContent.ts';
import {
  computeRichTextBottomScrollV,
  computeRichTextLineCount,
  computeRichTextMaxScrollH,
  computeRichTextMaxScrollV,
  computeRichTextTextHeight,
  computeRichTextTextWidth,
} from './richTextMetrics.ts';
import { createTextLabelData } from './textLabel.ts';
import { ensureTextLayout, getTextLayout } from './textLabelLayout.ts';
import type {
  RichText,
  RichTextData,
  RichTextRuntime,
  TextFieldChangeEvent,
  TextFieldLinkEvent,
  TextFieldScrollEvent,
  TextFieldSignals,
  TextLabel,
} from './types.ts';
import { RichTextKind } from './types.ts';

export function appendRichTextString(source: RichText, value: string): void {
  if (value.length === 0) return;
  const previousText = source.data.text;
  source.data.text += value;
  invalidateRichTextContent(source);
  emitTextFieldChange(source, previousText);
}

// Per-kind layout-params hook for ensureTextLayout: assembles RichText's multi-format/html content
// (cached on the runtime) plus the wrap/multiline constraints. Password masking, when the editable-input
// slot enables it, is applied by computeRichTextContent via getRichTextPasswordCharacter.
export function buildRichTextLayoutParams(source: Readonly<TextLabel>, measure: TextMeasureFunction): TextLayoutParams {
  const richText = source as Readonly<RichText>;
  const data = richText.data;
  const runtime = getNode2DRuntime(richText) as RichTextRuntime;
  const content = getRichTextContent(runtime);
  computeRichTextContent(content, data, getRichTextPasswordCharacter(richText) ?? undefined);
  return {
    formatRanges: content.formatRanges,
    height: data.height,
    measure,
    multiline: data.multiline,
    text: content.text,
    // Vertical alignment only means something within a fixed-height box; an auto-fit field has no
    // slack, so pass 'top' and leave the block at the content origin.
    verticalAlign: data.autoSize === 'none' ? data.verticalAlign : 'top',
    width: data.wordWrap ? data.width : 10000,
    wordWrap: data.wordWrap,
    wrappedTrailingWhitespace: data.wrappedTrailingWhitespace,
  };
}

export function clearRichTextFormatRanges(source: RichText): void {
  source.data.textFormatRanges.length = 0;
  invalidateRichTextContent(source);
}

// The field-box bounds in local space. A fixed field (autoSize 'none') is exactly the user width/
// height at the origin. Under autoSize, the box is the measured field size (textWidth/textHeight +
// gutter), positioned by the left/right/center anchor relative to the original width — so 'right'
// grows leftward and 'center' splits the difference. The layout is ensured on demand here, which is
// what lets autoSize bounds be queried before the text is ever rendered. Before any measure provider
// is registered the layout is unavailable, so it falls back to the fixed field box.
export function computeRichTextLocalBoundsRectangle(out: Rectangle, source: Readonly<BoundsNode<Node2DFields>>): void {
  const richText = source as RichText;
  const data = richText.data;
  if (data.autoSize === 'none') {
    out.x = 0;
    out.y = 0;
    out.width = data.width;
    out.height = data.height;
    return;
  }

  ensureTextLayout(richText);
  const layout = getTextLayout(richText);
  if (layout === null) {
    out.x = 0;
    out.y = 0;
    out.width = data.width;
    out.height = data.height;
    return;
  }

  computeTextBoundsRectangle(out, data, layout);
}

export function createRichText(): RichText {
  return createNode2D(RichTextKind, createRichTextData, createRichTextRuntime) as RichText;
}

export function createRichTextData(): RichTextData {
  const _data = createTextLabelData() as RichTextData;
  _data.background = false;
  _data.backgroundColor = 0xffffffff;
  _data.border = false;
  _data.borderColor = 0x000000ff;
  _data.height = 100;
  _data.width = 100;
  _data.condenseWhite = false;
  _data.defaultTextFormat = {};
  _data.maxChars = -1;
  _data.mouseWheelEnabled = true;
  _data.multiline = true;
  _data.scrollH = 0;
  _data.scrollV = 1;
  _data.selectable = true;
  _data.textColor = 0x000000ff;
  _data.textFormatRanges = [];
  _data.wordWrap = false;
  return _data;
}

export function createRichTextRuntime(): RichTextRuntime {
  const out = createNode2DRuntime(defaultMethods) as RichTextRuntime;
  // buildTextLayoutParams is a text-specific per-kind seam, not a display-object trait, so no
  // trait-init copies it off defaultMethods — assign it onto the runtime directly.
  out.buildTextLayoutParams = buildRichTextLayoutParams;
  out.textLayout = null;
  out.textLayoutUsingContentId = -1;
  out.textLayoutUsingText = null;
  out.richTextContent = undefined;
  out.selectionBeginIndex = 0;
  out.selectionEndIndex = 0;
  // null until enableTextInput(node) opts this field into editing (docs/text-architecture-handoff.md,
  // Track A). A static RichText leaves it null and pulls no input code.
  out.input = null;
  // null until enableTextFieldSignals(source) is called; setters emit only when non-null.
  out.textFieldSignals = null;
  return out;
}

export function createTextFieldSignals(): TextFieldSignals {
  const out = allocateEntity<TextFieldSignals>();
  initializeTextFieldSignals(out);
  return out;
}

// Checks whether the given point (in field-local space) is over a hyperlink, and if so emits
// `onTextFieldLink` on the signals group (when enabled). Returns the link URL or null.
// Callers that already have the layout can call `getRichTextLinkAtPoint` from `@flighthq/textlayout`
// directly; this is the convenience entry that also fires the signal and ensures layout first.
export function dispatchRichTextLinkAtPoint(source: RichText, x: number, y: number): string | null {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return null;
  const url = getRichTextLinkAtPoint(layout, x, y);
  if (url !== null) {
    const signals = (getNode2DRuntime(source) as RichTextRuntime).textFieldSignals;
    if (signals !== null) {
      const event: TextFieldLinkEvent = { url, x, y };
      signals.onTextFieldLink.emit(event);
    }
  }
  return url;
}

export function dispatchRichTextWheel(source: RichText, deltaLines: number, layout?: Readonly<TextLayoutResult>): void {
  setRichTextScrollV(source, source.data.scrollV + Math.round(deltaLines), layout);
}

export function enableTextFieldSignals(source: RichText): TextFieldSignals {
  const runtime = getNode2DRuntime(source) as RichTextRuntime;
  return (runtime.textFieldSignals ??= createTextFieldSignals());
}

export function getRichTextBottomScrollV(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 1;
  return computeRichTextBottomScrollV(source.data, layout);
}

export function getRichTextCharIndexAtPoint(source: Readonly<RichText>, x: number, y: number): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return -1;
  return computeRichTextCharIndexAtPoint(layout, x, y);
}

export function getRichTextDefaultTextFormat(source: Readonly<RichText>): Readonly<TextFormat> {
  return source.data.defaultTextFormat;
}

// Returns the effective merged TextFormat at the given character index: begins from
// defaultTextFormat and overlays every textFormatRange whose span covers the index.
export function getRichTextFormatRangeAt(out: TextFormat, source: Readonly<RichText>, index: number): void {
  const data = source.data;
  let merged: TextFormat = { ...data.defaultTextFormat };
  for (const range of data.textFormatRanges) {
    if (index >= range.start && index < range.end) {
      merged = mergeTextFormat(merged, range.format);
    }
  }
  const keys = Object.keys(merged) as (keyof TextFormat)[];
  for (const key of keys) {
    (out as Record<string, unknown>)[key] = merged[key];
  }
}

export function getRichTextFormatRangeByIndex(out: TextFormatRange, source: Readonly<RichText>, i: number): boolean {
  const range = source.data.textFormatRanges[i];
  if (range === undefined) return false;
  out.start = range.start;
  out.end = range.end;
  out.format = range.format;
  return true;
}

export function getRichTextFormatRangeCount(source: Readonly<RichText>): number {
  return source.data.textFormatRanges.length;
}

// Writes into `out` every format range overlapping the span `[beginIndex, endIndex)` — the symmetric
// read partner of removeRichTextFormatRangesIn (same half-open overlap test). The ranges are pushed by
// reference in their stored order; `out` is cleared first. This is the OpenFL getTextFormat(begin, end)
// read half, leaving range merging (mergeTextFormat) to the caller when a single effective format is wanted.
export function getRichTextFormatRangesIn(
  out: TextFormatRange[],
  source: Readonly<RichText>,
  beginIndex: number,
  endIndex: number,
): void {
  out.length = 0;
  for (const range of source.data.textFormatRanges) {
    if (range.start < endIndex && range.end > beginIndex) out.push(range);
  }
}

export function getRichTextLength(source: Readonly<RichText>): number {
  return source.data.text.length;
}

export function getRichTextLineCount(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 0;
  return computeRichTextLineCount(layout);
}

export function getRichTextLineMetrics(
  source: Readonly<RichText>,
  lineIndex: number,
): Readonly<TextLineMetrics> | null {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return null;
  return computeRichTextLineMetrics(layout, lineIndex);
}

export function getRichTextMaxScrollH(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 0;
  return computeRichTextMaxScrollH(source.data, layout);
}

export function getRichTextMaxScrollV(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 1;
  return computeRichTextMaxScrollV(source.data, layout);
}

// The character a field masks its text with, or null when not masking. Password state lives on the
// editable-input slot (enableTextInput), not on RichTextData, so a static RichText is never masked.
// Shared by buildRichTextLayoutParams and every RichText renderer that self-measures its content.
export function getRichTextPasswordCharacter(source: Readonly<RichText>): string | null {
  const input = (getNode2DRuntime(source) as RichTextRuntime).input;
  return input !== null && input.displayAsPassword ? input.passwordCharacter : null;
}

export function getRichTextRuntime(source: Readonly<RichText>): Readonly<RichTextRuntime> {
  return getNode2DRuntime(source) as RichTextRuntime;
}

export function getRichTextString(source: Readonly<RichText>): string {
  return source.data.text;
}

export function getRichTextTextHeight(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 0;
  return computeRichTextTextHeight(layout);
}

export function getRichTextTextWidth(source: Readonly<RichText>): number {
  ensureTextLayout(source);
  const layout = getTextLayout(source);
  if (layout === null) return 0;
  return computeRichTextTextWidth(layout);
}

export function getTextFieldSignals(source: Readonly<RichText>): TextFieldSignals | null {
  return (getNode2DRuntime(source) as RichTextRuntime).textFieldSignals;
}

export function initializeTextFieldSignals(out: EntityConstruction<TextFieldSignals>): void {
  out.onTextFieldChange = createSignal();
  out.onTextFieldLink = createSignal();
  out.onTextFieldScroll = createSignal();
}

// Inserts `value` at the given character `index` (clamped to `[0, text.length]`), then shifts all
// format ranges that start or end at or after the insertion point forward by `value.length`. Ranges
// that start before the insertion point are extended if they cover it; all other ranges shift as a
// block. This preserves the user's formatting intent on both sides of the cut point.
export function insertRichTextString(source: RichText, index: number, value: string): void {
  if (value.length === 0) return;
  const text = source.data.text;
  const clampedIndex = Math.max(0, Math.min(text.length, index));
  const previousText = text;
  source.data.text = text.slice(0, clampedIndex) + value + text.slice(clampedIndex);
  const delta = value.length;
  for (const range of source.data.textFormatRanges) {
    if (range.start >= clampedIndex) {
      range.start += delta;
      range.end += delta;
    } else if (range.end > clampedIndex) {
      // Range straddles the insertion point: extend its end so it continues to cover the same chars
      // and also the newly-inserted text (the natural intent for a range that was "open" at the cut).
      range.end += delta;
    }
  }
  invalidateRichTextContent(source);
  emitTextFieldChange(source, previousText);
}

export function removeRichTextFormatRangesIn(source: RichText, begin: number, end: number): void {
  const ranges = source.data.textFormatRanges;
  let changed = false;
  for (let i = ranges.length - 1; i >= 0; i--) {
    const r = ranges[i];
    // Remove ranges that overlap [begin, end) entirely or partially
    if (r.start < end && r.end > begin) {
      ranges.splice(i, 1);
      changed = true;
    }
  }
  if (changed) invalidateRichTextContent(source);
}

// Replaces the substring `[beginIndex, endIndex)` with `value`. Both indices are clamped to
// `[0, text.length]`; if `beginIndex >= endIndex` after clamping, the call degenerates to an insert.
// Format ranges are re-indexed: ranges fully inside the replaced span are removed; ranges that
// straddle either boundary are trimmed to the boundary; all ranges starting at or after `endIndex`
// are shifted by the net length delta.
export function replaceRichTextString(source: RichText, beginIndex: number, endIndex: number, value: string): void {
  const text = source.data.text;
  const start = Math.max(0, Math.min(text.length, beginIndex));
  const end = Math.max(start, Math.min(text.length, endIndex));
  const previousText = text;
  source.data.text = text.slice(0, start) + value + text.slice(end);
  const removedLength = end - start;
  const delta = value.length - removedLength;
  const ranges = source.data.textFormatRanges;
  for (let i = ranges.length - 1; i >= 0; i--) {
    const r = ranges[i];
    if (r.start >= end) {
      // Entirely after the replaced span: shift.
      r.start += delta;
      r.end += delta;
    } else if (r.end <= start) {
      // Entirely before: no change.
    } else if (r.start >= start && r.end <= end) {
      // Fully inside the replaced span: remove.
      ranges.splice(i, 1);
    } else if (r.start < start && r.end > end) {
      // Spans both boundaries: shrink by the net delta.
      r.end += delta;
    } else if (r.start < start) {
      // Left overlap: trim end to the start of the replaced region, then account for insert.
      r.end = start + value.length;
    } else {
      // Right overlap (r.start >= start, r.start < end, r.end > end): trim start to after insert.
      r.start = start + value.length;
      r.end += delta;
    }
  }
  invalidateRichTextContent(source);
  if (previousText !== source.data.text) emitTextFieldChange(source, previousText);
}

export function setRichTextBackground(source: RichText, value: boolean): void {
  if (source.data.background === value) return;
  source.data.background = value;
  invalidateNodeLocalContent(source);
}

/** Sets the background fill color, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). */
export function setRichTextBackgroundColor(source: RichText, value: number): void {
  if (source.data.backgroundColor === value) return;
  source.data.backgroundColor = value;
  invalidateNodeLocalContent(source);
}

export function setRichTextBorder(source: RichText, value: boolean): void {
  if (source.data.border === value) return;
  source.data.border = value;
  invalidateNodeLocalContent(source);
}

/** Sets the border color, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). */
export function setRichTextBorderColor(source: RichText, value: number): void {
  if (source.data.borderColor === value) return;
  source.data.borderColor = value;
  invalidateNodeLocalContent(source);
}

export function setRichTextCondenseWhite(source: RichText, value: boolean): void {
  if (source.data.condenseWhite === value) return;
  source.data.condenseWhite = value;
  invalidateRichTextContent(source);
}

// Populates the field from a resolved RichTextContent — the plain `text` plus its `formatRanges` —
// and invalidates. This is the explicit path for markup: the caller parses `htmlText`-subset markup
// with `parseTextMarkup(html)` from @flighthq/text-markup and hands the resulting content here, rather
// than assigning a markup string that the runtime silently parses. The format ranges are copied so the
// field does not alias the caller's array (mirroring createRichTextData). Password masking and the
// base default format still apply at layout, independent of how the content was produced.
export function setRichTextContent(source: RichText, content: Readonly<RichTextContent>): void {
  const previousText = source.data.text;
  if (equalsRichTextContent(source.data, content)) return;
  source.data.text = content.text;
  source.data.textFormatRanges = content.formatRanges.map((range) => ({ ...range }));
  invalidateRichTextContent(source);
  if (previousText !== content.text) emitTextFieldChange(source, previousText);
}

export function setRichTextDefaultTextFormat(source: RichText, value: TextFormat): void {
  if (equalsRichTextFormat(source.data.defaultTextFormat, value)) return;
  source.data.defaultTextFormat = value;
  invalidateRichTextContent(source);
}

export function setRichTextFormatRange(
  source: RichText,
  format: TextFormat,
  start = 0,
  end = source.data.text.length,
): void {
  const previous = source.data.textFormatRanges[source.data.textFormatRanges.length - 1];
  // Ranges are ordered overrides, so only an exact repeat of the most recent range is guaranteed to
  // be semantically inert. An older equal range may have been superseded by a later one and must not
  // suppress a new override.
  if (
    previous !== undefined &&
    previous.start === start &&
    previous.end === end &&
    equalsRichTextFormat(previous.format, format)
  )
    return;
  source.data.textFormatRanges.push(createTextFormatRange(format, start, end));
  invalidateRichTextContent(source);
}

export function setRichTextHeight(source: RichText, value: number): void {
  if (source.data.height === value) return;
  source.data.height = value;
  invalidateNodeLocalContent(source);
  invalidateNodeLocalBounds(source);
}

export function setRichTextMaxChars(source: RichText, value: number): void {
  if (source.data.maxChars === value) return;
  source.data.maxChars = value;
  invalidateNodeLocalContent(source);
}

export function setRichTextMouseWheelEnabled(source: RichText, value: boolean): void {
  if (source.data.mouseWheelEnabled === value) return;
  source.data.mouseWheelEnabled = value;
  invalidateNodeLocalContent(source);
}

export function setRichTextMultiline(source: RichText, value: boolean): void {
  if (source.data.multiline === value) return;
  source.data.multiline = value;
  invalidateRichTextContent(source);
  invalidateNodeLocalBounds(source);
}

export function setRichTextScrollH(source: RichText, value: number, layout?: Readonly<TextLayoutResult>): void {
  const max = layout != null ? computeRichTextMaxScrollHFromLayout(source.data, layout) : Infinity;
  const clamped = Math.max(0, Math.min(max, Math.round(value)));
  if (source.data.scrollH === clamped) return;
  const previousScrollH = source.data.scrollH;
  const previousScrollV = source.data.scrollV;
  source.data.scrollH = clamped;
  invalidateNodeLocalContent(source);
  emitTextFieldScroll(source, previousScrollH, previousScrollV);
}

export function setRichTextScrollV(source: RichText, value: number, layout?: Readonly<TextLayoutResult>): void {
  const max = layout != null ? computeRichTextMaxScrollVFromLayout(source.data, layout) : Infinity;
  const clamped = Math.max(1, Math.min(max, Math.round(value)));
  if (source.data.scrollV === clamped) return;
  const previousScrollH = source.data.scrollH;
  const previousScrollV = source.data.scrollV;
  source.data.scrollV = clamped;
  invalidateNodeLocalContent(source);
  emitTextFieldScroll(source, previousScrollH, previousScrollV);
}

export function setRichTextSelectable(source: RichText, value: boolean): void {
  if (source.data.selectable === value) return;
  source.data.selectable = value;
  invalidateNodeLocalContent(source);
}

// Assigning the same string is a no-op, exactly as it is for every other setter in this package.
// It used to invalidate anyway — the equality test existed, but only to gate the change signal, so a
// field re-assigned its current text still re-laid-out and re-rasterized. That is the common case,
// not a rare one: `setRichTextString(field, score.toString())` in a frame loop rewrites the same
// string most frames, and each one paid for a full text layout that changed nothing. The sibling
// setTextLabelString already guarded this; RichText was the odd one out.
export function setRichTextString(source: RichText, value: string): void {
  const previousText = source.data.text;
  if (previousText === value) return;
  source.data.text = value;
  invalidateRichTextContent(source);
  emitTextFieldChange(source, previousText);
}

/**
 * Sets the text color used where no format range sets one, a packed 0xRRGGBBAA color
 * (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`).
 */
export function setRichTextTextColor(source: RichText, value: number): void {
  if (source.data.textColor === value) return;
  source.data.textColor = value;
  invalidateNodeLocalContent(source);
}

// Vertical alignment repositions the glyphs within the (unchanged) height box, so it invalidates only
// the content revision — the field's bounds are the fixed height/width box and do not move. Mirrors
// setRichTextTextColor's content-only invalidation.
export function setRichTextVerticalAlign(source: RichText, value: TextVerticalAlign): void {
  if (source.data.verticalAlign === value) return;
  source.data.verticalAlign = value;
  invalidateNodeLocalContent(source);
}

export function setRichTextWidth(source: RichText, value: number): void {
  if (source.data.width === value) return;
  source.data.width = value;
  invalidateNodeLocalContent(source);
  invalidateNodeLocalBounds(source);
}

export function setRichTextWordWrap(source: RichText, value: boolean): void {
  if (source.data.wordWrap === value) return;
  source.data.wordWrap = value;
  invalidateRichTextContent(source);
  invalidateNodeLocalBounds(source);
}

// Sets what spaces at an automatic wrap do: hang past the wrap edge, or stay on the line and count
// toward its width and alignment.
export function setRichTextWrappedTrailingWhitespace(source: RichText, value: TextWrappedTrailingWhitespace): void {
  if (source.data.wrappedTrailingWhitespace === value) return;
  source.data.wrappedTrailingWhitespace = value;
  invalidateRichTextContent(source);
  invalidateNodeLocalBounds(source);
}

const defaultMethods: Partial<MethodsOf<RichTextRuntime>> = {
  computeLocalBoundsRectangle: computeRichTextLocalBoundsRectangle,
};

// A content change always re-rasterizes the field. It only changes the field's bounds when autoSize
// is active; a fixed field (autoSize 'none') keeps its user-set width/height, so bounds stay put.
function invalidateRichTextContent(source: RichText): void {
  invalidateNodeLocalContent(source);
  if (source.data.autoSize !== 'none') invalidateNodeLocalBounds(source);
}

function equalsRichTextContent(data: Readonly<RichTextData>, content: Readonly<RichTextContent>): boolean {
  if (data.text !== content.text || data.textFormatRanges.length !== content.formatRanges.length) return false;
  for (let i = 0; i < data.textFormatRanges.length; i++) {
    const current = data.textFormatRanges[i];
    const next = content.formatRanges[i];
    if (
      current.start !== next.start ||
      current.end !== next.end ||
      !equalsRichTextFormat(current.format, next.format)
    ) {
      return false;
    }
  }
  return true;
}

function equalsRichTextFormat(a: Readonly<TextFormat>, b: Readonly<TextFormat>): boolean {
  const aKeys = Object.keys(a) as Array<keyof TextFormat>;
  const bKeys = Object.keys(b) as Array<keyof TextFormat>;
  if (aKeys.length !== bKeys.length) return false;
  for (const key of aKeys) {
    if (!Object.prototype.hasOwnProperty.call(b, key)) return false;
    if (key === 'tabStops') {
      const aStops = a.tabStops;
      const bStops = b.tabStops;
      if (aStops === bStops) continue;
      if (aStops === undefined || bStops === undefined || aStops.length !== bStops.length) return false;
      for (let i = 0; i < aStops.length; i++) if (aStops[i] !== bStops[i]) return false;
    } else if (key === 'variations') {
      const aVariations = a.variations;
      const bVariations = b.variations;
      if (aVariations === bVariations) continue;
      if (aVariations === undefined || bVariations === undefined || aVariations.length !== bVariations.length)
        return false;
      for (let i = 0; i < aVariations.length; i++) {
        if (aVariations[i].axis !== bVariations[i].axis || aVariations[i].value !== bVariations[i].value) return false;
      }
    } else if (a[key] !== b[key]) {
      return false;
    }
  }
  return true;
}

function computeRichTextMaxScrollHFromLayout(data: Readonly<RichTextData>, layout: Readonly<TextLayoutResult>): number {
  const fieldW = data.autoSize === 'none' || data.wordWrap ? data.width : layout.textWidth + 4;
  return Math.max(0, Math.ceil(layout.textWidth - Math.max(0, fieldW - 4)));
}

function computeRichTextMaxScrollVFromLayout(data: Readonly<RichTextData>, layout: Readonly<TextLayoutResult>): number {
  if (layout.numLines <= 1) return 1;
  const fieldH = data.autoSize === 'none' ? data.height : layout.textHeight + 4;
  const visibleH = Math.max(0, fieldH - 4);
  let total = 0;
  let count = 0;
  for (const h of layout.lineHeights) {
    if (count > 0 && total + h > visibleH) break;
    total += h;
    count++;
  }
  return Math.max(1, layout.numLines - Math.max(1, count) + 1);
}

// Emits onTextFieldChange when the signals group is enabled. Callers must supply `previousText`
// captured before the mutation; `source.data.text` is the new text at call time.
function emitTextFieldChange(source: Readonly<RichText>, previousText: string): void {
  const signals = (getNode2DRuntime(source) as RichTextRuntime).textFieldSignals;
  if (signals === null) return;
  const event: TextFieldChangeEvent = { previousText, text: source.data.text };
  signals.onTextFieldChange.emit(event);
}

// Emits onTextFieldScroll when the signals group is enabled. Callers must supply `previousScrollH`
// and `previousScrollV` captured before the mutation.
function emitTextFieldScroll(source: Readonly<RichText>, previousScrollH: number, previousScrollV: number): void {
  const signals = (getNode2DRuntime(source) as RichTextRuntime).textFieldSignals;
  if (signals === null) return;
  const event: TextFieldScrollEvent = {
    previousScrollH,
    previousScrollV,
    scrollH: source.data.scrollH,
    scrollV: source.data.scrollV,
  };
  signals.onTextFieldScroll.emit(event);
}
