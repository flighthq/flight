// Generated from crates/flight-text/src/text_format_font.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { TextFormat } from '@flighthq/textformat/contract';

/**
 * The keyword a 2D canvas context's `fontKerning` (or the CSS `font-kerning` property) takes for a
 * format: `none` when the format turns kerning off, else `normal`. Layout applies pair kerning
 * unless the format sets `kerning` to false, so a context that measures or draws the format sets
 * this beside its font string; a browser's default would kern a run that layout placed unkerned.
 */
export function computeTextFormatFontKerningString(format: Readonly<TextFormat>): 'none' | 'normal' {
  if (format.kerning === false) {
    return 'none';
  }
  return 'normal';
}

export function computeTextFormatFontString(format: Readonly<TextFormat>): string {
  const style = (format.italic ?? false) ? 'italic' : 'normal';
  const weight = (format.bold ?? false) ? 'bold' : 'normal';
  const size = format.size ?? 12;
  const family = format.font ?? 'sans-serif';
  return `${style} ${weight} ${size}px ${family}`;
}

/**
 * The CSS length a 2D canvas context's `letterSpacing` takes for a format's tracking, in pixels, and
 * `0px` when the format sets none. A text measure function reports advances that include the format's
 * tracking, so every context that measures or draws the format sets this beside its font string;
 * contexts are reused across formats, so an unset format must still reset it.
 */
export function computeTextFormatLetterSpacingString(format: Readonly<TextFormat>): string {
  const spacing = format.letterSpacing ?? 0;
  return `${spacing}px`;
}
