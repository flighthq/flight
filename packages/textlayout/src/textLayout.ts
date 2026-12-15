import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import {
  getTextFormatAscent,
  getTextFormatDescent,
  getTextFormatLeading,
  mergeTextFormat,
} from '@flighthq/textformat/contract';
import type { TextFormatRangeRaw as TextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat } from '@flighthq/textformat/contract';
import type { TextDirection, TextFontMetricsFunction, TextMeasureFunction } from '@flighthq/textshaper/contract';

import { createTextLayoutGroup } from './textLayoutGroup.ts';
import { getTextLineBreaks } from './textLineBreaks.ts';
import type {
  TextJustification,
  TextLayoutGroup,
  TextLayoutParams,
  TextLayoutResult,
  TextVerticalAlign,
  TextWrappedTrailingWhitespace,
} from './types.ts';

/** Inner padding (px) between a text box edge and its content, applied on every side. */
export const TEXT_LAYOUT_GUTTER = 2;

const _lineBreaks: number[] = [];
const _charAdvances: number[] = [];
// Paragraph-final line indices collected by buildGroups, consumed by justifyLines.
// Lines at these indices must not be justified (CSS standard: last line of a paragraph is left).
const _paragraphLastLines: Set<number> = new Set();

export function computeTextLayout(out: TextLayoutResult, params: TextLayoutParams): void {
  const {
    text,
    formatRanges,
    width,
    measure,
    wordWrap = false,
    multiline = false,
    autoSize = 'none',
    border = false,
    direction = 'LeftToRight',
    fontMetrics = null,
    justification = 'interWord',
    maxLines = -1,
    truncationCharacter = '…',
    verticalAlign = 'top',
    wrappedTrailingWhitespace = 'hang',
  } = params;

  if (!text || formatRanges.length === 0) {
    out.groups.length = 0;
    out.lineAscents.length = 0;
    out.lineDescents.length = 0;
    out.lineHeights.length = 0;
    out.lineLeadings.length = 0;
    out.lineWidths.length = 0;
    out.numLines = 1;
    out.textHeight = 0;
    out.textWidth = 0;
    return;
  }

  getTextLineBreaks(_lineBreaks, text);
  _paragraphLastLines.clear();
  buildGroups(
    out.groups,
    _paragraphLastLines,
    text,
    formatRanges,
    _lineBreaks,
    width,
    measure,
    fontMetrics,
    wordWrap,
    wrappedTrailingWhitespace,
    multiline,
    maxLines,
    truncationCharacter,
  );
  writeLineMetrics(out, out.groups);

  // Alignment shifts require knowing per-line widths first.
  applyAlignment(out.groups, width, out.lineWidths, direction, justification, _paragraphLastLines, text);

  // Vertical alignment shifts the whole block within the container height, so it needs the final
  // content height (out.textHeight) computed by writeLineMetrics above.
  applyVerticalAlignment(out.groups, params.height, out.textHeight, verticalAlign);

  // autoSize is intentionally not applied here — callers (scene graph /
  // renderer) own the node's width/height and apply the result themselves.
  void autoSize;
  void border;
}

// ---------------------------------------------------------------------------
// Internal helpers
// ---------------------------------------------------------------------------

// UTF-16 units in the code point at index: 2 for a surrogate pair, else 1.
function codePointLength(text: string, index: number): number {
  return (text.codePointAt(index) ?? 0) > 0xffff ? 2 : 1;
}

function charAdvances(
  out: number[],
  text: string,
  format: TextFormat,
  start: number,
  end: number,
  measure: TextMeasureFunction,
  widths: Map<number, number>,
  startX = 0,
): void {
  out.length = 0;
  // The measure function's advances already include the format's letter spacing (a shaper applies
  // tracking per glyph, a canvas measures with `letterSpacing` set), so it is not added here.
  const tabStops = format.tabStops;
  const kerningEnabled = format.kerning !== false;
  let currentX = startX;

  // Iterate codepoints so surrogate pairs (emoji, astral scripts) are not split.
  let i = start;
  while (i < end) {
    const cp = text.codePointAt(i) ?? 0;
    const charLen = cp > 0xffff ? 2 : 1;
    let advance: number;

    if (cp === 9 /* \t */) {
      advance = getTabAdvance(currentX, tabStops, measure, format);
      out.push(advance);
      currentX += advance;
      i += charLen;
      continue;
    }

    // Look ahead for the next codepoint to compute a kerned pair advance.
    const nextStart = i + charLen;
    if (kerningEnabled && nextStart < end && text.charCodeAt(nextStart) !== 9 /* \t */) {
      const nextCp = text.codePointAt(nextStart) ?? 0;
      const nextLen = nextCp > 0xffff ? 2 : 1;
      let nextW = widths.get(nextCp);
      if (nextW === undefined) {
        const measured: number = measure(text.slice(nextStart, nextStart + nextLen), format);
        widths.set(nextCp, measured);
        nextW = measured;
      }
      // A pair key sits above every single code point: first + (second + 1) * 0x110000.
      const pairKey = cp + (nextCp + 1) * 0x110000;
      let pairW = widths.get(pairKey);
      if (pairW === undefined) {
        const measured: number = measure(
          text.slice(i, i + charLen) + text.slice(nextStart, nextStart + nextLen),
          format,
        );
        widths.set(pairKey, measured);
        pairW = measured;
      }
      advance = pairW - nextW;
    } else {
      let charW = widths.get(cp);
      if (charW === undefined) {
        const measured: number = measure(text.slice(i, i + charLen), format);
        widths.set(cp, measured);
        charW = measured;
      }
      advance = charW;
    }
    out.push(advance);
    currentX += advance;
    i += charLen;
  }
}

// Layout measures every character and every kerning pair on its own, so the same one- and
// two-code-point strings are measured over and over. A layout remembers those widths for its own
// duration only, so a face loaded between layouts is always seen. Widths are kept per format object:
// a different object, even an equal one, measures afresh.
function getShortRunWidths(shortRuns: Map<TextFormat, Map<number, number>>, format: TextFormat): Map<number, number> {
  let widths = shortRuns.get(format);
  if (widths === undefined) {
    widths = new Map();
    shortRuns.set(format, widths);
  }
  return widths;
}

// Writes a format's line ascent and descent in pixels to _verticalMetrics: the host font's own values
// when fontMetrics reads the face, scaled from font units by size / unitsPerEm, else the size-derived
// approximation.
function readFormatVerticalMetrics(format: Readonly<TextFormat>, fontMetrics: TextFontMetricsFunction | null): void {
  const metrics = fontMetrics !== null ? fontMetrics(format) : null;
  if (metrics !== null && metrics.unitsPerEm > 0) {
    const scale = (format.size ?? DEFAULT_TEXT_SIZE) / metrics.unitsPerEm;
    _verticalMetrics.ascent = metrics.ascent * scale;
    _verticalMetrics.descent = metrics.descent * scale;
    return;
  }
  _verticalMetrics.ascent = getTextFormatAscent(format);
  _verticalMetrics.descent = getTextFormatDescent(format);
}

function sumAdvances(positions: number[]): number {
  let total = 0;
  for (const p of positions) total += p;
  return total;
}

function getTabAdvance(
  currentX: number,
  tabStops: number[] | undefined,
  measure: TextMeasureFunction,
  format: TextFormat,
): number {
  if (tabStops != null && tabStops.length > 0) {
    for (const stop of tabStops) {
      if (stop > currentX) return stop - currentX;
    }
  }
  // Default: advance to next multiple of 4 spaces
  const spaceW = measure('    ', format) / 4;
  const tabW = Math.max(spaceW, 1) * 4;
  return tabW - (currentX % tabW);
}

// ---------------------------------------------------------------------------
// Layout group construction
// ---------------------------------------------------------------------------

function buildGroups(
  out: TextLayoutGroup[],
  paragraphLastLines: Set<number>,
  text: string,
  formatRanges: readonly TextFormatRange[],
  lineBreaks: number[],
  containerWidth: number,
  measure: TextMeasureFunction,
  fontMetrics: TextFontMetricsFunction | null,
  wordWrap: boolean,
  wrappedTrailingWhitespace: TextWrappedTrailingWhitespace,
  multiline: boolean,
  maxLines: number,
  truncationCharacter: string,
): void {
  out.length = 0;
  const groups = out;

  let rangeIndex = 0;
  let formatRange = formatRanges[0];
  let currentFormat: TextFormat = { ...formatRange.format };
  // Short-run widths measured so far in this layout, per format object (see getShortRunWidths).
  const shortRuns = new Map<TextFormat, Map<number, number>>();

  // Paragraph-level properties — taken from the first character of each paragraph.
  let leftMargin = currentFormat.leftMargin ?? 0;
  let rightMargin = currentFormat.rightMargin ?? 0;
  let blockIndent = currentFormat.blockIndent ?? 0;
  let indent = currentFormat.indent ?? 0;
  let firstLineOfParagraph = true;
  // Bullet: hanging-indent prefix for list items. Set when bullet format starts a paragraph.
  let bulletPending = false;
  const bulletChar = '•'; // •

  // Line-level metrics.
  readFormatVerticalMetrics(currentFormat, fontMetrics);
  let ascent = _verticalMetrics.ascent;
  let descent = _verticalMetrics.descent;
  let leading = getTextFormatLeading(currentFormat);
  let lineHeight = Math.ceil(ascent + descent + leading);
  let maxAscent = ascent;
  let maxLineHeight = lineHeight;

  let textIndex = 0;
  let lineIndex = 0;
  let offsetX = 0;
  let offsetY = 0;

  // Track whether truncation has been applied to stop further placement.
  let truncated = false;

  let breakCount = 0;
  let breakIndex = lineBreaks.length > 0 ? lineBreaks[0] : -1;
  let spaceIndex = text.indexOf(' ');

  let activeGroup: TextLayoutGroup | null = null;

  // --- Local helpers that close over the mutable state above ---

  function baseX(): number {
    return TEXT_LAYOUT_GUTTER + leftMargin + blockIndent + (firstLineOfParagraph ? indent : 0);
  }

  function wrapWidth(): number {
    return containerWidth - TEXT_LAYOUT_GUTTER - rightMargin - baseX();
  }

  function updateLineMetrics(): void {
    readFormatVerticalMetrics(currentFormat, fontMetrics);
    ascent = _verticalMetrics.ascent;
    descent = _verticalMetrics.descent;
    leading = getTextFormatLeading(currentFormat);
    lineHeight = Math.ceil(ascent + descent + leading);
    if (lineHeight > maxLineHeight) maxLineHeight = lineHeight;
    if (ascent > maxAscent) maxAscent = ascent;
  }

  function updateParagraphMetrics(): void {
    firstLineOfParagraph = true;
    leftMargin = currentFormat.leftMargin ?? 0;
    rightMargin = currentFormat.rightMargin ?? 0;
    blockIndent = currentFormat.blockIndent ?? 0;
    indent = currentFormat.indent ?? 0;
    // Detect bullet format at paragraph start.
    bulletPending = currentFormat.bullet === true;
  }

  function advanceFormatRange(): boolean {
    if (rangeIndex < formatRanges.length - 1) {
      rangeIndex++;
      formatRange = formatRanges[rangeIndex];
      currentFormat = mergeTextFormat(currentFormat, formatRange.format);
      return true;
    }
    return false;
  }

  // Finalise the current line: set max ascent/height on all groups in it,
  // then advance the pen to the next line.
  function commitLine(): void {
    removeLineEndTracking();
    for (let i = groups.length - 1; i >= 0; i--) {
      const g = groups[i];
      if (g.lineIndex < lineIndex) break;
      g.ascent = maxAscent;
      g.height = maxLineHeight;
    }
    offsetY += maxLineHeight;
    maxAscent = 0;
    maxLineHeight = 0;
    lineIndex++;
    offsetX = 0;
    firstLineOfParagraph = false;
    activeGroup = null;
    updateLineMetrics();
  }

  // Letter spacing follows every glyph, but none belongs after the last glyph of a line: drop it
  // from the line's final advance so line widths, alignment and justification measure the ink.
  // A line ending in a space or tab keeps its advance, since that glyph is spacing already. A
  // zero-length group (a bullet in the hanging indent) ends no glyph of the line's text, so it is
  // passed over rather than read as the character before it.
  function removeLineEndTracking(): void {
    for (let i = groups.length - 1; i >= 0; i--) {
      const group = groups[i];
      if (group.lineIndex < lineIndex) return;
      if (group.positions.length === 0 || group.startIndex === group.endIndex) continue;
      const last = text.charCodeAt(group.endIndex - 1);
      if (last === 0x20 || last === 0x09) return;
      const tracking = group.format.letterSpacing ?? 0;
      group.positions[group.positions.length - 1] -= tracking;
      group.width -= tracking;
      return;
    }
  }

  // Check whether maxLines has been reached. If so, append the truncation
  // character to the last visible line and mark truncated.
  // Must be called after commitLine(), so lineIndex points one past the last committed line.
  function checkTruncation(): boolean {
    if (maxLines < 0 || lineIndex < maxLines) return false;
    // The last committed line index is lineIndex - 1.
    const lastLineIndex = lineIndex - 1;
    // Append truncation character to last visible group on that line if it fits.
    if (truncationCharacter.length > 0 && groups.length > 0) {
      // Find the last group on the last committed line.
      let lastGroup: TextLayoutGroup | null = null;
      for (let i = groups.length - 1; i >= 0; i--) {
        if (groups[i].lineIndex === lastLineIndex) {
          lastGroup = groups[i];
          break;
        }
      }
      if (lastGroup !== null) {
        const ellipsisW = measure(truncationCharacter, lastGroup.format);
        const available = containerWidth - TEXT_LAYOUT_GUTTER - rightMargin - lastGroup.offsetX;
        // Trim characters from the end of the last group until the ellipsis fits.
        while (lastGroup.positions.length > 0) {
          const usedW = sumAdvances(lastGroup.positions);
          if (usedW + ellipsisW <= available) break;
          const trimmed = lastGroup.positions.pop() ?? 0;
          lastGroup.width -= trimmed;
          lastGroup.endIndex--;
          if (lastGroup.endIndex <= lastGroup.startIndex) break;
        }
        // Build a synthetic group for the ellipsis using the last group's format.
        const ellipsisGroup = createTextLayoutGroup(lastGroup.format, lastGroup.endIndex, lastGroup.endIndex);
        const ellipsisOffsetX = lastGroup.offsetX + lastGroup.width;
        ellipsisGroup.positions = [ellipsisW];
        ellipsisGroup.width = ellipsisW;
        ellipsisGroup.offsetX = ellipsisOffsetX;
        ellipsisGroup.ascent = lastGroup.ascent;
        ellipsisGroup.descent = lastGroup.descent;
        ellipsisGroup.leading = lastGroup.leading;
        ellipsisGroup.lineIndex = lastLineIndex;
        ellipsisGroup.offsetY = lastGroup.offsetY;
        ellipsisGroup.height = lastGroup.height;
        groups.push(ellipsisGroup);
      }
    }
    truncated = true;
    return true;
  }

  // Emit a bullet glyph at the start of a list-item paragraph.
  function emitBullet(): void {
    if (!bulletPending) return;
    bulletPending = false;
    // Respect listMarker: 'none' suppresses the glyph while keeping paragraph indent.
    if (currentFormat.listMarker === 'none') {
      if (indent <= 0) indent = Math.ceil(measure(bulletChar, currentFormat)) + 2;
      return;
    }
    const bulletW = measure(bulletChar, currentFormat);
    // Hanging-indent: the bullet occupies the indent area before the text margin.
    const bulletGroup = createTextLayoutGroup(currentFormat, textIndex, textIndex);
    bulletGroup.positions = [bulletW];
    bulletGroup.width = bulletW;
    // Position bullet in the indent area to the left of baseX.
    bulletGroup.offsetX = TEXT_LAYOUT_GUTTER + leftMargin + blockIndent;
    bulletGroup.ascent = ascent;
    bulletGroup.descent = descent;
    bulletGroup.leading = leading;
    bulletGroup.lineIndex = lineIndex;
    bulletGroup.offsetY = offsetY + TEXT_LAYOUT_GUTTER;
    bulletGroup.height = lineHeight;
    groups.push(bulletGroup);
    // An explicit positive indent set by the user always wins, even if it is
    // narrower than the bullet glyph (the text may then overlap the bullet) —
    // the user owns the hanging-indent width. Only when no indent is supplied
    // (indent <= 0) do we auto-compute one wide enough to clear the bullet.
    if (indent <= 0) {
      indent = Math.ceil(bulletW) + 2;
    }
  }

  // Place a contiguous span [start, end) of text, respecting format range
  // boundaries (may emit multiple groups if the span crosses a format change).
  function placeSpan(start: number, end: number): void {
    let idx = start;

    while (idx < end) {
      const rangeEnd = Math.min(end, formatRange.end);

      if (idx < rangeEnd) {
        if (activeGroup === null || activeGroup.startIndex !== activeGroup.endIndex) {
          activeGroup = createTextLayoutGroup(formatRange.format, idx, rangeEnd);
          groups.push(activeGroup);
        } else {
          activeGroup.format = formatRange.format;
          activeGroup.startIndex = idx;
          activeGroup.endIndex = rangeEnd;
        }

        charAdvances(
          activeGroup.positions,
          text,
          currentFormat,
          idx,
          rangeEnd,
          measure,
          getShortRunWidths(shortRuns, currentFormat),
          offsetX + baseX(),
        );
        const spanWidth = sumAdvances(activeGroup.positions);
        activeGroup.offsetX = offsetX + baseX();
        activeGroup.ascent = ascent;
        activeGroup.descent = descent;
        activeGroup.leading = leading;
        activeGroup.lineIndex = lineIndex;
        activeGroup.offsetY = offsetY + TEXT_LAYOUT_GUTTER;
        activeGroup.width = spanWidth;
        activeGroup.height = lineHeight;

        offsetX += spanWidth;
        idx = rangeEnd;
      }

      if (idx >= end) break;

      if (!advanceFormatRange()) break;
      updateLineMetrics();
    }

    textIndex = end;

    // Step past exhausted format ranges so the next placeSpan call starts
    // in the right range.
    while (textIndex >= formatRange.end && rangeIndex < formatRanges.length - 1) {
      advanceFormatRange();
      updateLineMetrics();
    }
  }

  // Measure a span without placing it (saves/restores rangeIndex state).
  function measureSpan(
    start: number,
    end: number,
  ): { inkWidth: number; positions: number[]; tracking: number[]; width: number } {
    if (start >= end) return { inkWidth: 0, positions: [], tracking: [], width: 0 };

    const savedRangeIndex = rangeIndex;
    // currentFormat is only ever replaced, never mutated, so the reference itself is the snapshot,
    // and spans measured after the restore keep sharing its short-run widths.
    const savedFormat = currentFormat;
    const savedFormatRange = formatRange;

    let idx = start;
    const allPositions: number[] = [];
    const allTracking: number[] = [];

    while (idx < end) {
      const rangeEnd = Math.min(end, formatRange.end);
      if (idx < rangeEnd) {
        charAdvances(
          _charAdvances,
          text,
          currentFormat,
          idx,
          rangeEnd,
          measure,
          getShortRunWidths(shortRuns, currentFormat),
          offsetX + baseX() + sumAdvances(allPositions),
        );
        const tracking = currentFormat.letterSpacing ?? 0;
        for (const p of _charAdvances) {
          allPositions.push(p);
          allTracking.push(text.charCodeAt(idx) === 0x09 ? 0 : tracking);
          idx += codePointLength(text, idx);
        }
        idx = rangeEnd;
      }
      if (idx >= end) break;
      if (!advanceFormatRange()) break;
    }

    // Restore
    rangeIndex = savedRangeIndex;
    formatRange = savedFormatRange;
    currentFormat = savedFormat;

    // inkWidth leaves out the tracking after the span's last glyph, which a line end drops.
    const width = sumAdvances(allPositions);
    const inkWidth = width - (allTracking[allTracking.length - 1] ?? 0);
    return { inkWidth, positions: allPositions, tracking: allTracking, width };
  }

  // Place the word [textIndex, wordEnd) across as many lines as it needs, breaking at code-point
  // boundaries, then place the run [wordEnd, segmentEnd) (a trailing space or nothing) after its
  // last piece. Widths are measured across format ranges, so each piece is the longest prefix that
  // fits in the space left on its line, and always at least one glyph.
  function breakLongWord(wordEnd: number, segmentEnd: number): void {
    let remaining = textIndex;

    while (remaining < wordEnd) {
      if (truncated) return;
      const { inkWidth, positions: advances, tracking } = measureSpan(remaining, wordEnd);
      if (offsetX + inkWidth <= wrapWidth()) break;

      let count = 0;
      let charCount = 0;
      let w = 0;
      let i = remaining;
      while (i < wordEnd && count < advances.length) {
        const cpLen = Math.min(codePointLength(text, i), wordEnd - i);
        if (offsetX + w + advances[count] - tracking[count] > wrapWidth()) break;
        w += advances[count];
        count++;
        charCount += cpLen;
        i += cpLen;
      }
      if (charCount === 0) charCount = Math.min(codePointLength(text, remaining), wordEnd - remaining);

      placeSpan(remaining, remaining + charCount);
      commitLine();
      if (checkTruncation()) return;
      remaining += charCount;
    }
    if (remaining < segmentEnd) placeSpan(remaining, segmentEnd);
  }

  // Place the word [textIndex, wordEnd) and the run [wordEnd, segmentEnd) after it. Under word
  // wrap, a word that overruns a line with content moves to the next line, and a word wider than
  // a whole line is broken at glyph boundaries.
  function placeWord(wordEnd: number, segmentEnd: number): void {
    if (!wordWrap || containerWidth < TEXT_LAYOUT_GUTTER * 2) {
      placeSpan(textIndex, segmentEnd);
      return;
    }
    let wordWidth = measureSpan(textIndex, wordEnd).inkWidth;
    if (offsetX > 0 && offsetX + wordWidth > wrapWidth()) {
      if (wrappedTrailingWhitespace === 'hang') trimTrailingSpace();
      commitLine();
      if (checkTruncation()) return;
      wordWidth = measureSpan(textIndex, wordEnd).inkWidth;
    }
    if (offsetX + wordWidth > wrapWidth()) breakLongWord(wordEnd, segmentEnd);
    else placeSpan(textIndex, segmentEnd);
  }

  // Every space before the wrap hangs past the wrap edge, as in CSS: none of them counts toward the
  // line's width, alignment or justification, so the line's ink is what gets placed. A run of
  // spaces may span several format groups.
  function trimTrailingSpace(): void {
    for (let i = groups.length - 1; i >= 0; i--) {
      const group = groups[i];
      if (group.lineIndex !== lineIndex) return;
      if (group.positions.length === 0) continue;
      while (
        group.positions.length > 0 &&
        group.endIndex > group.startIndex &&
        text.charCodeAt(group.endIndex - 1) === 0x20
      ) {
        group.width -= group.positions.pop() ?? 0;
        group.endIndex--;
      }
      if (group.positions.length > 0) return;
      // A group of nothing but spaces would still stretch the line to its pen position.
      groups.splice(i, 1);
      activeGroup = null;
    }
  }

  // ---------------------------------------------------------------------------
  // Main loop
  // ---------------------------------------------------------------------------

  updateLineMetrics();
  updateParagraphMetrics();

  while (textIndex <= text.length) {
    if (truncated) break;

    // Emit pending bullet at the start of each list-item paragraph.
    emitBullet();

    const hasBreak = breakIndex !== -1;
    const breakBeforeSpace = hasBreak && (spaceIndex === -1 || breakIndex <= spaceIndex);

    if (breakBeforeSpace) {
      // Place text up to the line break character.
      if (textIndex <= breakIndex) {
        placeWord(breakIndex, breakIndex);
        activeGroup = null;
      }
      if (truncated) break;

      commitLine();
      // The just-committed line (lineIndex - 1) ends a paragraph — do not justify it.
      paragraphLastLines.add(lineIndex - 1);
      if (checkTruncation()) break;

      if (!multiline) break;

      textIndex = breakIndex + 1;
      breakCount++;
      breakIndex = breakCount < lineBreaks.length ? lineBreaks[breakCount] : -1;
      spaceIndex = text.indexOf(' ', textIndex);

      updateParagraphMetrics();
      updateLineMetrics();
    } else if (spaceIndex !== -1) {
      // Place the word before this space together with the space itself.
      const wordEnd = spaceIndex + 1;
      placeWord(spaceIndex, wordEnd);
      spaceIndex = text.indexOf(' ', wordEnd);
    } else {
      // No more spaces or breaks — place the remainder of the text.
      if (textIndex >= text.length) break;

      placeWord(text.length, text.length);
      break;
    }
  }

  // Commit the final line.
  removeLineEndTracking();
  for (let i = groups.length - 1; i >= 0; i--) {
    const g = groups[i];
    if (g.lineIndex < lineIndex) break;
    g.ascent = maxAscent || g.ascent;
    g.height = maxLineHeight || g.height;
  }
  // The current lineIndex is always the last paragraph's final line (never justified).
  paragraphLastLines.add(lineIndex);
}

// ---------------------------------------------------------------------------
// Alignment pass
// ---------------------------------------------------------------------------

function applyAlignment(
  groups: TextLayoutGroup[],
  containerWidth: number,
  lineWidths: number[],
  direction: TextDirection,
  justification: TextJustification,
  paragraphLastLines: ReadonlySet<number>,
  text: string,
): void {
  for (const g of groups) {
    const lineW = lineWidths[g.lineIndex];
    const align = g.format.align ?? 'left';
    let shift = 0;

    // Resolve direction-relative aliases.
    const resolved =
      align === 'start'
        ? direction === 'RightToLeft'
          ? 'right'
          : 'left'
        : align === 'end'
          ? direction === 'RightToLeft'
            ? 'left'
            : 'right'
          : align;

    if (resolved === 'right') {
      shift = containerWidth - lineW - TEXT_LAYOUT_GUTTER * 2;
    } else if (resolved === 'center') {
      shift = (containerWidth - lineW - TEXT_LAYOUT_GUTTER * 2) / 2;
    } else if (resolved === 'justify' && justification !== 'none') {
      // Justify is applied per-line across groups on the same line; handled below.
    }

    if (shift !== 0) g.offsetX += shift;
  }

  // Inter-word justification pass: for each line where align === 'justify',
  // distribute residual width across inter-word spaces. The last line of each
  // paragraph (tracked in paragraphLastLines) is left-aligned per CSS standard.
  justifyLines(groups, containerWidth, lineWidths, justification, paragraphLastLines, text);
}

// Shifts every line's offsetY so the text block sits at the top / middle / bottom of the container
// height. The block occupies `contentHeight` (the laid-out textHeight) plus a gutter on the top and
// bottom — mirroring computeTextBoundsHeight — so the free space is `height - (contentHeight + 2*gutter)`.
// When that slack is <= 0 the container is not taller than its content and the pass is inert. Only glyph
// positions move; the content metrics (textHeight/textWidth) are the block's own size and stay unchanged.
// Auto-sizing fields pass verticalAlign 'top' from their layout-param builder (an auto-fit box has no
// meaningful container height to align within), so this pass only ever acts on fixed-height fields.
function applyVerticalAlignment(
  groups: TextLayoutGroup[],
  containerHeight: number,
  contentHeight: number,
  verticalAlign: TextVerticalAlign,
): void {
  if (verticalAlign === 'top') return;
  const slack = containerHeight - (contentHeight + TEXT_LAYOUT_GUTTER * 2);
  if (slack <= 0) return;
  const shift = verticalAlign === 'middle' ? slack / 2 : slack;
  for (const g of groups) g.offsetY += shift;
}

function justifyLines(
  groups: TextLayoutGroup[],
  containerWidth: number,
  lineWidths: number[],
  justification: TextJustification,
  paragraphLastLines: ReadonlySet<number>,
  text: string,
): void {
  if (justification === 'none') return;

  const lineCount = lineWidths.length;

  for (let li = 0; li < lineCount; li++) {
    if (paragraphLastLines.has(li)) continue;

    const lineGroups: TextLayoutGroup[] = [];
    for (const g of groups) {
      if (g.lineIndex === li && g.format.align === 'justify') lineGroups.push(g);
    }
    if (lineGroups.length === 0) continue;

    const lineW = lineWidths[li];
    const available = containerWidth - TEXT_LAYOUT_GUTTER * 2;
    const residual = available - lineW;
    if (residual <= 0) continue;

    if (justification === 'interCharacter') {
      let charCount = 0;
      for (const g of lineGroups) charCount += g.positions.length;
      const gapCount = Math.max(0, charCount - 1);
      if (gapCount === 0) continue;
      const extraPerGap = residual / gapCount;
      let accumulated = 0;
      const lastGroup = lineGroups[lineGroups.length - 1];
      for (const g of lineGroups) {
        g.offsetX += accumulated;
        let groupExtra = 0;
        const lastPos = g === lastGroup ? g.positions.length - 1 : g.positions.length;
        for (let ci = 0; ci < lastPos; ci++) {
          g.positions[ci] += extraPerGap;
          accumulated += extraPerGap;
          groupExtra += extraPerGap;
        }
        g.width += groupExtra;
      }
    } else {
      // interWord: count actual space characters across all groups on the line.
      let spaceCount = 0;
      for (const g of lineGroups) {
        let textIndex = g.startIndex;
        for (let ci = 0; ci < g.positions.length && textIndex < g.endIndex; ci++) {
          const codepoint = text.codePointAt(textIndex) ?? 0;
          if (codepoint === 0x20) spaceCount++;
          textIndex += codepoint > 0xffff ? 2 : 1;
        }
      }
      if (spaceCount === 0) continue;

      const extraPerSpace = residual / spaceCount;
      let accumulated = 0;
      for (const g of lineGroups) {
        g.offsetX += accumulated;
        let groupExtra = 0;
        let textIndex = g.startIndex;
        for (let ci = 0; ci < g.positions.length && textIndex < g.endIndex; ci++) {
          const codepoint = text.codePointAt(textIndex) ?? 0;
          if (codepoint === 0x20) {
            g.positions[ci] += extraPerSpace;
            accumulated += extraPerSpace;
            groupExtra += extraPerSpace;
          }
          textIndex += codepoint > 0xffff ? 2 : 1;
        }
        g.width += groupExtra;
      }
    }
  }
}

// ---------------------------------------------------------------------------
// Line metrics pass
// ---------------------------------------------------------------------------

function writeLineMetrics(out: TextLayoutResult, groups: readonly TextLayoutGroup[]): void {
  out.lineAscents.length = 0;
  out.lineDescents.length = 0;
  out.lineHeights.length = 0;
  out.lineLeadings.length = 0;
  out.lineWidths.length = 0;
  out.textWidth = 0;
  out.textHeight = 0;
  out.numLines = 0;

  for (const g of groups) {
    while (g.lineIndex >= out.numLines) {
      out.lineAscents.push(0);
      out.lineDescents.push(0);
      out.lineHeights.push(0);
      out.lineLeadings.push(0);
      out.lineWidths.push(0);
      out.numLines++;
    }

    const li = g.lineIndex;
    out.lineAscents[li] = Math.max(out.lineAscents[li], g.ascent);
    out.lineDescents[li] = Math.max(out.lineDescents[li], g.descent);
    out.lineHeights[li] = Math.max(out.lineHeights[li], g.height);
    if (g.leading > out.lineLeadings[li]) out.lineLeadings[li] = g.leading;

    const rightEdge = g.offsetX - TEXT_LAYOUT_GUTTER + g.width;
    if (rightEdge > out.lineWidths[li]) out.lineWidths[li] = rightEdge;
    if (rightEdge > out.textWidth) out.textWidth = rightEdge;

    const bottom = Math.ceil(g.offsetY - TEXT_LAYOUT_GUTTER + g.ascent + g.descent);
    if (bottom > out.textHeight) out.textHeight = bottom;
  }

  if (out.numLines === 0) out.numLines = 1;
}

// ---------------------------------------------------------------------------
// Public helpers
// ---------------------------------------------------------------------------

export function createTextLayoutResult(): TextLayoutResult {
  const out = allocateEntity<TextLayoutResult>();
  initializeTextLayoutResult(out);
  return out;
}

export function initializeTextLayoutResult(out: EntityConstruction<TextLayoutResult>): void {
  out.groups = [];
  out.lineAscents = [];
  out.lineDescents = [];
  out.lineHeights = [];
  out.lineLeadings = [];
  out.lineWidths = [];
  out.numLines = 0;
  out.textHeight = 0;
  out.textWidth = 0;
}

export function isTextLayoutTruncated(layout: Readonly<TextLayoutResult>, params: Readonly<TextLayoutParams>): boolean {
  if (params.maxLines === undefined || params.maxLines < 0) return false;
  return layout.numLines >= params.maxLines && layout.groups.length > 0;
}

// The size a format without one is set in, matching @flighthq/textformat's default.
const DEFAULT_TEXT_SIZE = 12;
// Scratch output of readFormatVerticalMetrics.
const _verticalMetrics = { ascent: 0, descent: 0 };
