// Generated from crates/flight-textformat/src/font_variation.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

/**
 * One readonly OpenType tag/value record. Custom tags remain strings, as in the source.
 */
export interface FontVariation {
  readonly axis: string;
  readonly value: number;
}

export const FontVariationItalic = 'ital' as const;

export const FontVariationOpticalSize = 'opsz' as const;

export const FontVariationSlant = 'slnt' as const;

export const FontVariationWeight = 'wght' as const;

export const FontVariationWidth = 'wdth' as const;

/**
 * Returns the registered OpenType italic axis tag.
 */
export function fontVariationItalic(): string {
  return FontVariationItalic;
}

/**
 * Returns the registered OpenType optical size axis tag.
 */
export function fontVariationOpticalSize(): string {
  return FontVariationOpticalSize;
}

/**
 * Returns the registered OpenType slant axis tag.
 */
export function fontVariationSlant(): string {
  return FontVariationSlant;
}

/**
 * Returns the registered OpenType weight axis tag.
 */
export function fontVariationWeight(): string {
  return FontVariationWeight;
}

/**
 * Returns the registered OpenType width axis tag.
 */
export function fontVariationWidth(): string {
  return FontVariationWidth;
}
