import type {
  BitmapFont as BitmapFontRaw,
  BitmapFontData,
  BitmapFontEncoding,
  BitmapFontGlyphExplanation,
  BitmapFontSummary,
} from '@flighthq/bitmapfont/contract';
import {
  createBitmapFont,
  createBitmapFontFromGlyphAtlas,
  createGlyphSourceFromBitmapFont,
  explainBitmapFontGlyph,
  getBitmapFontEncoding,
  getBitmapFontGlyph,
  getBitmapFontKerning,
  getBitmapFontMetrics,
  getBitmapFontPage,
  getBitmapFontPages,
  hasBitmapFontGlyph,
  summarizeBitmapFont,
} from '@flighthq/bitmapfont/contract';
import type { GlyphMetrics } from '@flighthq/font/contract';
import type { GlyphAtlas as GlyphAtlasRaw, GlyphEntry, GlyphSource } from '@flighthq/glyphatlas/contract';
import type { TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlyphAtlas } from './glyphAtlas.ts';
import { TextureAtlas } from './textureAtlas.ts';

export class BitmapFont extends Entity {
  declare readonly raw: BitmapFontRaw;

  constructor(raw: BitmapFontRaw) {
    super(raw);
  }

  static create(data: Readonly<BitmapFontData>): BitmapFont {
    return new BitmapFont(createBitmapFont(data));
  }

  /** Freezes a live `GlyphAtlas` into a static `BitmapFont` — the dynamic cache's contents as a fixed
   *  font, so a build step can bake what a run actually rasterized and ship it instead of rasterizing
   *  again at startup.
   *
   *  This lives in `@flighthq/bitmapfont` rather than in `@flighthq/glyphatlas` because a conversion
   *  constructor belongs to the package that owns the PRODUCT, the same way `createImageResourceFromBitmap`
   *  lives in `@flighthq/image`. Each contract comes directly from its owning package, preserving the
   *  dependency direction from bitmapfont to glyphatlas, textureatlas, and texture without a Types facade.
   *
   *  The page is CPU-only: the atlas's own bitmap is already a valid `TextureSource` under the flat
   *  texture model, so the font's page is a `TextureAtlas` over a bitmap-sourced `Texture` with no GPU
   *  work and no readback. Whichever backend consumes the font uploads it later through the ordinary
   *  kind-keyed resolver path, exactly as it would for any other bitmap-sourced texture.
   *
   *  The result is a snapshot: later rasterization into the source atlas does not reach the font, and the
   *  font holds its own reference to the atlas bitmap. */
  static createFromGlyphAtlas(atlas: GlyphAtlas | Readonly<GlyphAtlasRaw>): BitmapFont {
    return BitmapFont.from(createBitmapFontFromGlyphAtlas(atlas instanceof Entity ? atlas.raw : atlas));
  }

  static override from(raw: BitmapFontRaw): BitmapFont {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BitmapFont(raw);
    if (wrapper instanceof BitmapFont) return wrapper;
    throw new TypeError('Cannot create BitmapFont: the entity already has a different wrapper');
  }

  get encoding(): BitmapFontEncoding {
    return this.raw.encoding;
  }

  set encoding(value: BitmapFontEncoding) {
    this.raw.encoding = value;
  }

  get glyphs(): Map<number, GlyphEntry> {
    return this.raw.glyphs;
  }

  set glyphs(value: Map<number, GlyphEntry>) {
    this.raw.glyphs = value;
  }

  get kerning(): Map<number, number> {
    return this.raw.kerning;
  }

  set kerning(value: Map<number, number>) {
    this.raw.kerning = value;
  }

  get metrics(): GlyphMetrics {
    return this.raw.metrics;
  }

  set metrics(value: GlyphMetrics) {
    this.raw.metrics = value;
  }

  get pages(): readonly (TextureAtlasRaw | undefined)[] {
    return this.raw.pages;
  }

  set pages(value: readonly (TextureAtlasRaw | undefined)[]) {
    this.raw.pages = value;
  }

  createGlyphSourceFrom(): GlyphSource {
    return createGlyphSourceFromBitmapFont(this.raw);
  }

  /** Reports why `getBitmapFontGlyph` returned null for `codepoint`, or why the glyph it returned will
   *  still draw nothing, as plain data.
   *
   *  The lookup's null sentinel covers two situations a caller resolves differently — a font that does not
   *  cover the codepoint wants a fallback font, a font with no page images wants a repaired asset — and a
   *  third the sentinel cannot report at all, because it is not null: a glyph that exists and is zero-sized.
   *  A space is the ordinary case of that, and it is the one worth naming, since "the glyph is there and
   *  draws nothing on purpose" and "the glyph is missing" look identical from a blank screen.
   *
   *  A pure read of the font's own maps: no rasterizing, no allocation beyond the returned record, and the
   *  same answer every time for a given font. Cheap enough to call per missing glyph while diagnosing. */
  explainGlyph(codepoint: number): BitmapFontGlyphExplanation {
    return explainBitmapFontGlyph(this.raw, codepoint);
  }

  /** Return the font's pixel encoding. */
  getEncoding(): BitmapFontEncoding {
    return getBitmapFontEncoding(this.raw);
  }

  getGlyph(codepoint: number): GlyphEntry | null {
    return getBitmapFontGlyph(this.raw, codepoint);
  }

  getKerning(left: number, right: number): number {
    return getBitmapFontKerning(this.raw, left, right);
  }

  getMetrics(): Readonly<GlyphMetrics> {
    return getBitmapFontMetrics(this.raw);
  }

  getPage(page?: number): TextureAtlas | null {
    const raw = getBitmapFontPage(this.raw, page);
    return raw === null || raw === undefined ? raw : TextureAtlas.from(raw);
  }

  getPages(): readonly (TextureAtlasRaw | undefined)[] {
    return getBitmapFontPages(this.raw);
  }

  hasGlyph(codepoint: number): boolean {
    return hasBitmapFontGlyph(this.raw, codepoint);
  }

  /** Summarizes a font's size and coverage as plain data: glyph and kerning-pair counts, page count, the
   *  CPU-side bytes its page images occupy, and the codepoint range.
   *
   *  Fonts are the largest fixed asset in a text-heavy scene and their cost is invisible from the API: a
   *  CJK-covering font carries hundreds of times the glyphs of a Latin one through exactly the same
   *  surface. This is what a budget check, a build report, or a debug overlay reads.
   *
   *  The byte figure comes from `getTextureAtlasByteSize` rather than from width times height, which
   *  matters for two reasons: a compressed page costs its payload rather than four bytes per pixel, and a
   *  page that is unbound or already uploaded-and-released costs nothing. That makes `byteSize` a LOWER
   *  BOUND on a font mid-load rather than an estimate; `pageCount` is what shows the gap. */
  summarize(): BitmapFontSummary {
    return summarizeBitmapFont(this.raw);
  }
}
