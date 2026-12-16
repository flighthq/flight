import type { GlyphMetrics } from '@flighthq/font/contract';
import type {
  GlyphAtlas as GlyphAtlasRaw,
  GlyphAtlasEntryExplanation,
  GlyphAtlasOptions,
  GlyphAtlasRuntime,
  GlyphEntry,
  GlyphSource,
} from '@flighthq/glyphatlas/contract';
import {
  clearGlyphAtlasDirty,
  createGlyphAtlas,
  createGlyphSourceFromGlyphAtlas,
  disposeGlyphAtlas,
  explainGlyphAtlasEntry,
  getGlyphAtlasBitmap,
  getGlyphAtlasDirtyRegion,
  getGlyphAtlasEntry,
  getGlyphAtlasKerning,
  getGlyphAtlasLayoutVersion,
  getGlyphAtlasMetrics,
} from '@flighthq/glyphatlas/contract';

import { Bitmap } from './bitmap.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { Rectangle } from './rectangle.ts';

export class GlyphAtlas extends Entity {
  declare readonly raw: GlyphAtlasRaw;

  constructor(raw: GlyphAtlasRaw) {
    super(raw);
  }

  static create(options: Readonly<GlyphAtlasOptions>): GlyphAtlas {
    return new GlyphAtlas(createGlyphAtlas(options));
  }

  static override from(raw: GlyphAtlasRaw): GlyphAtlas {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlyphAtlas(raw);
    if (wrapper instanceof GlyphAtlas) return wrapper;
    throw new TypeError('Cannot create GlyphAtlas: the entity already has a different wrapper');
  }

  get bitmap(): Bitmap {
    return Bitmap.from(getGlyphAtlasBitmap(this.raw));
  }

  get dirtyRegion(): Rectangle | null {
    const raw = getGlyphAtlasDirtyRegion(this.raw);
    return raw === null || raw === undefined ? raw : Rectangle.from(raw);
  }

  get layoutVersion(): number {
    return getGlyphAtlasLayoutVersion(this.raw);
  }

  get metrics(): Readonly<GlyphMetrics> {
    return getGlyphAtlasMetrics(this.raw);
  }

  get runtime(): GlyphAtlasRuntime {
    return this.raw.runtime;
  }

  set runtime(value: GlyphAtlasRuntime) {
    this.raw.runtime = value;
  }

  clearDirty(): void {
    clearGlyphAtlasDirty(this.raw);
  }

  createGlyphSourceFrom(): GlyphSource {
    return createGlyphSourceFromGlyphAtlas(this.raw);
  }

  dispose(): void {
    disposeGlyphAtlas(this.raw);
  }

  /** Reports why `getGlyphAtlasEntry` returns null for `codepoint`, as plain data.
   *
   *  `getGlyphAtlasEntry` returns a null sentinel for two genuinely different situations — a rasterizer
   *  that cannot produce the glyph, and a glyph too large for the atlas — and the caller's remedy differs:
   *  the first wants a different font or host, the second a larger atlas. The sentinel cannot carry that
   *  distinction, so this query answers it separately rather than the lookup growing an error type.
   *
   *  Recomputed against the backend pinned to this atlas, so it reflects the atlas as it stands now. It rasterizes the
   *  glyph to measure it, which is the same work the lookup does; call it when diagnosing, not per frame.
   *  A cached glyph reports `ok` without re-measuring. */
  explainEntry(codepoint: number): GlyphAtlasEntryExplanation {
    return explainGlyphAtlasEntry(this.raw, codepoint);
  }

  getEntry(codepoint: number): GlyphEntry | null {
    return getGlyphAtlasEntry(this.raw, codepoint);
  }

  getKerning(_left: number, _right: number): number {
    return getGlyphAtlasKerning(this.raw, _left, _right);
  }
}
