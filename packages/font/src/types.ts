import type { EntityRaw, EntityRuntime, EntityRuntimeKey } from '@flighthq/entity/contract';
import type { Path } from '@flighthq/path/contract';

export interface FontResource extends EntityRaw {
  [EntityRuntimeKey]: EntityRuntime | undefined;
  family: string;
  face: FontFace | null;
}

export interface FontUrl {
  format?: string;
  url: string;
}

export interface HostFontLoadingCapability {
  addFontFace(face: FontFace): void;
  checkFontFace(shorthand: string): boolean;
  loadFontFaces(shorthand: string): Promise<FontFace[]>;
  whenReady(): Promise<void>;
}

// An explicit URL byte source beside a font loader that constructs faces from bytes: each URL
// source is fetched to bytes, in order, before the loader sees it. A caller that passes none keeps
// the loader's own URL handling.
export interface HostFontUrlFetchCapability {
  fetchFontUrl(url: string): Promise<Uint8Array>;
}

// Shared vertical line metrics for a glyph source, in pixels at the source's size.
export interface GlyphMetrics {
  ascent: number;
  descent: number;
  lineGap: number;
}

export interface GlyphRasterizedBitmap {
  advance: number;
  bearingX: number;
  bearingY: number;
  height: number;
  pixels: Uint8Array<ArrayBuffer>;
  width: number;
}

// How a glyph's edge coverage is sampled. 'none' takes one sample at each pixel centre; 'greyscale'
// takes several for fractional coverage. Coloured subpixel antialiasing is not a value: every glyph
// bitmap is one coverage channel.
export type GlyphAntialiasing = 'greyscale' | 'none';

// How a glyph outline is fitted to the pixel grid before it is rasterized. 'light' snaps horizontal
// edges (baseline, x-height, cap height, stem ends) to whole pixel rows and interpolates the rest of
// the outline between them; 'full' also snaps vertical edges to whole columns and rounds the advance.
export type GlyphHinting = 'full' | 'light' | 'none';

// Per-atlas glyph rasterization options, passed unchanged to the selected host capability. An omitted
// antialiasing, hinting or subpixelOffsetX keeps the unhinted greyscale raster at the pen's whole-pixel
// origin. The three, with the font fields, are the glyph cache key: a cache that holds bitmaps for one
// set never serves another. subpixelOffsetX, in [0, 1), shifts the outline right by that fraction of a
// pixel, so a glyph whose pen falls between pixels draws at the pen's whole-pixel floor unresampled.
export interface GlyphRasterizeOptions {
  antialiasing?: GlyphAntialiasing;
  fontFamily: string;
  fontSize: number;
  fontStyle?: string;
  fontWeight?: number | string;
  hinting?: GlyphHinting;
  subpixelOffsetX?: number;
}

export interface HostGlyphRasterizerCapability {
  rasterize(codepoint: number, options: Readonly<GlyphRasterizeOptions>): GlyphRasterizedBitmap | null;
  measureMetrics?(options: Readonly<GlyphRasterizeOptions>): GlyphMetrics | null;
}

export type GlyphRasterizerOperation = keyof HostGlyphRasterizerCapability;

// Font-wide vertical metrics in the design-unit coordinate space of a GlyphOutlineSource.
export interface GlyphOutlineMetrics {
  ascent: number;
  descent: number;
  lineGap: number;
  unitsPerEm: number;
}

// An index-keyed vector-font seam. Missing codepoints map to -1; an empty-but-present glyph returns
// true with an empty path so its advance remains observable.
export interface GlyphOutlineSource {
  getGlyphOutline(out: Path, glyphIndex: number): boolean;
  getGlyphOutlineAdvance(glyphIndex: number): number;
  getGlyphOutlineIndexForCodePoint(codePoint: number): number;
  getGlyphOutlineMetrics(): Readonly<GlyphOutlineMetrics>;
}

export interface FontVariationAxis {
  readonly defaultValue: number;
  readonly max: number;
  readonly min: number;
  readonly name: string;
  readonly tag: string;
}
