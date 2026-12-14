import { appendPathClose, appendPathLineTo, appendPathMoveTo } from '@flighthq/path/contract';
import type { Path } from '@flighthq/path/contract';
import { describe, expect, it } from 'vitest';

import type { GlyphOutlineSource, GlyphRasterizedBitmap, HostGlyphRasterizerCapability } from './contract.ts';
import {
  allocateGlyphRasterizerBackendFromGlyphOutlineSource,
  allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource,
  initializeGlyphRasterizerBackendFromGlyphOutlineSource,
  initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource,
} from './glyphOutlineSource.ts';

describe('allocateGlyphRasterizerBackendFromGlyphOutlineSource', () => {
  it('maps codepoints to glyph indices and rasterizes design-unit outlines at the requested em size', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(createTestGlyphOutlineSource());
    const raster = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 20 });

    expect(raster).not.toBeNull();
    expect(raster!.advance).toBe(12);
    expect(raster!.bearingX).toBe(-3);
    expect(raster!.bearingY).toBe(17);
    expect(raster!.width).toBe(14);
    expect(raster!.height).toBe(22);
    expect(raster!.pixels.some((value, index) => index % 4 === 3 && value === 0xff)).toBe(true);
    expect(raster!.pixels[3]).toBe(0);
  });

  it('returns scaled outline metrics to glyphatlas', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(createTestGlyphOutlineSource());

    expect(backend.measureMetrics?.({ fontFamily: 'embedded', fontSize: 20 })).toEqual({
      ascent: 16,
      descent: 4,
      lineGap: 2,
    });
  });

  it('returns a zero-area raster with an advance for an empty glyph', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(createTestGlyphOutlineSource());

    expect(backend.rasterize(0x20, { fontFamily: 'embedded', fontSize: 20 })).toEqual({
      advance: 5,
      bearingX: 0,
      bearingY: 0,
      height: 0,
      pixels: new Uint8Array(),
      width: 0,
    });
  });

  it('leaves hinting unapplied, rasterizing and advancing as unhinted', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(
      createRectangleGlyphOutlineSource(0.25, 0.3, 2.6, 3.6, 3.4),
    );
    const unhinted = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1 })!;

    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, hinting: 'light' })).toEqual(unhinted);
    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, hinting: 'full' })).toEqual(unhinted);
    expect(unhinted.advance).toBe(3.4);
  });

  it('rasterizes full or empty pixels without antialiasing', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(
      createRectangleGlyphOutlineSource(0, 0, 2.6, 1, 3),
    );
    const raster = backend.rasterize(0x41, { antialiasing: 'none', fontFamily: 'embedded', fontSize: 1 })!;
    const alphas = readRasterAlphas(raster);

    expect(alphas.every((alpha) => alpha === 0 || alpha === 0xff)).toBe(true);
    expect(alphas.filter((alpha) => alpha === 0xff)).toHaveLength(3);
    const greyscale = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1 })!;
    expect(readRasterAlphas(greyscale).some((alpha) => alpha > 0 && alpha < 0xff)).toBe(true);
  });

  it('shifts the outline right by a subpixel offset and rejects offsets outside a pixel', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(
      createRectangleGlyphOutlineSource(0, 0, 1, 1, 1),
    );
    const raster = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, subpixelOffsetX: 0.5 })!;
    const row = readRasterAlphaRows(raster).find((alphas) => alphas.some((alpha) => alpha > 0))!;
    const inked = row.flatMap((alpha, column) => (alpha > 0 ? [[raster.bearingX + column, alpha]] : []));

    expect(inked).toEqual([
      [0, 0x80],
      [1, 0x80],
    ]);
    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, subpixelOffsetX: 1 })).toBeNull();
    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, subpixelOffsetX: -0.25 })).toBeNull();
    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, subpixelOffsetX: Number.NaN })).toBeNull();
  });

  it('sentinels for an unmapped codepoint or invalid em scale', () => {
    const backend = allocateGlyphRasterizerBackendFromGlyphOutlineSource(createTestGlyphOutlineSource());

    expect(backend.rasterize(0x42, { fontFamily: 'embedded', fontSize: 20 })).toBeNull();
    expect(backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 0 })).toBeNull();
  });
});

describe('allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource', () => {
  it('fits horizontal edges to whole rows for light hinting and keeps columns', () => {
    const backend = allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(
      createRectangleGlyphOutlineSource(0.25, 0.3, 2.5, 3.6, 3.4),
    );
    const raster = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, hinting: 'light' })!;
    const rows = readRasterAlphaRows(raster);
    const inked = rows.flatMap((row, index) => (row.some((alpha) => alpha > 0) ? [index] : []));

    expect(raster.bearingY - inked[0]).toBe(0);
    expect(inked).toHaveLength(4);
    expect(inked.every((row) => rows[row].join() === rows[inked[0]].join())).toBe(true);
    expect(rows[inked[1]].some((alpha) => alpha > 0 && alpha < 0xff)).toBe(true);
    expect(raster.advance).toBe(3.4);
  });

  it('fits both axes and rounds the advance for full hinting', () => {
    const backend = allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(
      createRectangleGlyphOutlineSource(0.25, 0.3, 2.6, 3.6, 3.4),
    );
    const raster = backend.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, hinting: 'full' })!;
    const alphas = readRasterAlphas(raster);

    expect(alphas.every((alpha) => alpha === 0 || alpha === 0xff)).toBe(true);
    expect(alphas.filter((alpha) => alpha === 0xff)).toHaveLength(3 * 4);
    expect(raster.advance).toBe(3);
  });

  it('matches the unhinted backend when hinting is none, shifted or not', () => {
    const source = createRectangleGlyphOutlineSource(0.25, 0.3, 2.6, 3.6, 3.4);
    const hinted = allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(source);
    const unhinted = allocateGlyphRasterizerBackendFromGlyphOutlineSource(source);

    for (const subpixelOffsetX of [0, 0.5]) {
      const options = { fontFamily: 'embedded', fontSize: 1, hinting: 'none' as const, subpixelOffsetX };
      expect(hinted.rasterize(0x41, options)).toEqual(unhinted.rasterize(0x41, options));
    }
    expect(hinted.measureMetrics?.({ fontFamily: 'embedded', fontSize: 2 })).toEqual(
      unhinted.measureMetrics?.({ fontFamily: 'embedded', fontSize: 2 }),
    );
  });
});

function createTestGlyphOutlineSource(): GlyphOutlineSource {
  return {
    getGlyphOutline(out: Path, glyphIndex: number): boolean {
      out.commands.length = 0;
      out.data.length = 0;
      out.winding = 'nonZero';
      if (glyphIndex === 1) return true;
      if (glyphIndex !== 0) return false;
      appendPathMoveTo(out, -100, -800);
      appendPathLineTo(out, 500, -800);
      appendPathLineTo(out, 500, 200);
      appendPathLineTo(out, -100, 200);
      appendPathClose(out);
      return true;
    },
    getGlyphOutlineAdvance(glyphIndex: number): number {
      return glyphIndex === 1 ? 250 : 600;
    },
    getGlyphOutlineIndexForCodePoint(codePoint: number): number {
      if (codePoint === 0x41) return 0;
      if (codePoint === 0x20) return 1;
      return -1;
    },
    getGlyphOutlineMetrics() {
      return { ascent: 800, descent: 200, lineGap: 100, unitsPerEm: 1000 };
    },
  };
}
describe('initializeGlyphRasterizerBackendFromGlyphOutlineSource', () => {
  it('is the construction initializer of allocateGlyphRasterizerBackendFromGlyphOutlineSource', () => {
    expect(typeof initializeGlyphRasterizerBackendFromGlyphOutlineSource).toBe('function');
  });
});

describe('initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource', () => {
  it('replaces both slots of an existing capability with the hinted backend', () => {
    const out: HostGlyphRasterizerCapability = { rasterize: () => null };
    initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource(
      out,
      createRectangleGlyphOutlineSource(0.25, 0.3, 2.6, 3.6, 3.4),
    );

    expect(out.rasterize(0x41, { fontFamily: 'embedded', fontSize: 1, hinting: 'full' })!.advance).toBe(3);
    expect(out.measureMetrics?.({ fontFamily: 'embedded', fontSize: 1 })).toEqual({
      ascent: 1,
      descent: 0,
      lineGap: 0,
    });
  });
});

// One rectangle glyph in pixel units (one unit per em, rasterized at size 1).
function createRectangleGlyphOutlineSource(
  left: number,
  top: number,
  right: number,
  bottom: number,
  advance: number,
): GlyphOutlineSource {
  return {
    getGlyphOutline(out: Path): boolean {
      appendPathMoveTo(out, left, top);
      appendPathLineTo(out, right, top);
      appendPathLineTo(out, right, bottom);
      appendPathLineTo(out, left, bottom);
      appendPathClose(out);
      return true;
    },
    getGlyphOutlineAdvance(): number {
      return advance;
    },
    getGlyphOutlineIndexForCodePoint(): number {
      return 0;
    },
    getGlyphOutlineMetrics() {
      return { ascent: 1, descent: 0, lineGap: 0, unitsPerEm: 1 };
    },
  };
}

function readRasterAlphaRows(raster: Readonly<GlyphRasterizedBitmap>): number[][] {
  const rows: number[][] = [];
  for (let row = 0; row < raster.height; row++) {
    const alphas: number[] = [];
    for (let column = 0; column < raster.width; column++)
      alphas.push(raster.pixels[(row * raster.width + column) * 4 + 3]);
    rows.push(alphas);
  }
  return rows;
}

function readRasterAlphas(raster: Readonly<GlyphRasterizedBitmap>): number[] {
  return readRasterAlphaRows(raster).flat();
}
