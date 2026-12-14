import { appendPathClose, appendPathLineTo, appendPathMoveTo } from '@flighthq/path/contract';
import type { Path } from '@flighthq/path/contract';
import { describe, expect, it } from 'vitest';

import type { GlyphOutlineSource, GlyphRasterizedBitmap, HostGlyphRasterizerCapability } from './contract.ts';
import {
  allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource,
  initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource,
} from './glyphOutlineHinting.ts';
import { allocateGlyphRasterizerBackendFromGlyphOutlineSource } from './glyphOutlineSource.ts';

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
