import { createTextFormatRange } from '@flighthq/textformat/contract';
import type { TextFormat, TextFormatRangeRaw as TextFormatRange } from '@flighthq/textformat/contract';

import type { CanvasTextFormatSupport } from './types.ts';

// The width a context that cannot apply letter spacing leaves out of `text`'s measurement: the format's
// spacing after every code point, as canvas and CSS letter spacing both place it, or 0 when the context
// applies spacing itself. A renderer that measures on such a context but draws with spacing (CSS
// `letter-spacing`) adds this to each measurement so layout matches what it draws.
export function computeCanvasTextLetterSpacingFallback(
  text: string,
  format: Readonly<TextFormat>,
  support: Readonly<CanvasTextFormatSupport>,
): number {
  if (support.letterSpacing) return 0;
  let codePoints = 0;
  for (let i = 0; i < text.length; i++) {
    const unit = text.charCodeAt(i);
    if (unit < 0xdc00 || unit > 0xdfff || i === 0 || (text.charCodeAt(i - 1) & 0xfc00) !== 0xd800) codePoints++;
  }
  return (format.letterSpacing ?? 0) * codePoints;
}

// Which text-format properties `context` applies. An engine that lacks `letterSpacing` or `fontKerning`
// on its 2D context ignores the assignment without error, so a renderer reads this once per context and
// resolves its formats with resolveCanvasTextFormatRanges before layout.
export function explainCanvasTextFormatSupport(context: object): CanvasTextFormatSupport {
  return { fontKerning: 'fontKerning' in context, letterSpacing: 'letterSpacing' in context };
}

// The format a 2D context actually draws: letter spacing dropped when the context cannot apply it, and
// kerning left on when the context cannot turn it off. Layout measured with this format places every
// run where the context draws it, and each run is still drawn whole and shaped. Returns `format`
// itself when the context applies the format as written.
export function resolveCanvasTextFormat(
  format: Readonly<TextFormat>,
  support: Readonly<CanvasTextFormatSupport>,
): Readonly<TextFormat> {
  const dropSpacing = !support.letterSpacing && (format.letterSpacing ?? 0) !== 0;
  const keepKerning = !support.fontKerning && format.kerning === false;
  if (!dropSpacing && !keepKerning) return format;
  const resolved: TextFormat = { ...format };
  if (dropSpacing) resolved.letterSpacing = undefined;
  if (keepKerning) resolved.kerning = undefined;
  return resolved;
}

// `ranges` with each format resolved for `support`. Returns `ranges` itself when every format is applied
// as written, so a context that supports both properties costs no allocation.
export function resolveCanvasTextFormatRanges(
  ranges: readonly TextFormatRange[],
  support: Readonly<CanvasTextFormatSupport>,
): readonly TextFormatRange[] {
  let out: TextFormatRange[] | null = null;
  for (let i = 0; i < ranges.length; i++) {
    const range = ranges[i];
    const format = resolveCanvasTextFormat(range.format, support);
    if (format === range.format && out === null) continue;
    out ??= ranges.slice(0, i);
    out.push(format === range.format ? range : createTextFormatRange(format as TextFormat, range.start, range.end));
  }
  return out ?? ranges;
}
