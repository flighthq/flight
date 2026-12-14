import { appendPathClose, appendPathLineTo, appendPathMoveTo } from '@flighthq/path/contract';
import type { Path } from '@flighthq/path/contract';
import { describe, expect, it } from 'vitest';

import type { GlyphOutlineSource } from './contract.ts';
import { rasterizeGlyphOutlineSource, resolveGlyphOutlineScale } from './glyphOutlineRaster.ts';

describe('rasterizeGlyphOutlineSource', () => {
  it('ignores hinting without a grid fit and hands the fit the requested level and offset', () => {
    const source = createSquareGlyphOutlineSource();
    const options = { fontFamily: 'embedded', fontSize: 1, hinting: 'full' as const, subpixelOffsetX: 0.5 };
    const calls: [number, string, number][] = [];

    const unfitted = rasterizeGlyphOutlineSource(source, 0x41, options, null)!;
    rasterizeGlyphOutlineSource(source, 0x41, options, (contours, scale, hinting, offsetX) => {
      calls.push([scale, hinting, offsetX]);
      return [contours[0][0], contours[0][1], contours[0][0] + 2, contours[0][1] + 2];
    });

    expect(unfitted.advance).toBe(2.5);
    expect(calls).toEqual([[1, 'full', 0.5]]);
  });

  it('does not call the grid fit when hinting is none', () => {
    let called = false;
    rasterizeGlyphOutlineSource(
      createSquareGlyphOutlineSource(),
      0x41,
      { fontFamily: 'embedded', fontSize: 1, hinting: 'none' },
      () => {
        called = true;
        return null;
      },
    );

    expect(called).toBe(false);
  });
});

describe('resolveGlyphOutlineScale', () => {
  it('divides the font size by the em and sentinels invalid values', () => {
    expect(resolveGlyphOutlineScale(1000, 20)).toBe(0.02);
    expect(resolveGlyphOutlineScale(0, 20)).toBeNull();
    expect(resolveGlyphOutlineScale(1000, Number.NaN)).toBeNull();
  });
});

function createSquareGlyphOutlineSource(): GlyphOutlineSource {
  return {
    getGlyphOutline(out: Path): boolean {
      appendPathMoveTo(out, 0, 0);
      appendPathLineTo(out, 2, 0);
      appendPathLineTo(out, 2, 2);
      appendPathLineTo(out, 0, 2);
      appendPathClose(out);
      return true;
    },
    getGlyphOutlineAdvance(): number {
      return 2.5;
    },
    getGlyphOutlineIndexForCodePoint(): number {
      return 0;
    },
    getGlyphOutlineMetrics() {
      return { ascent: 1, descent: 0, lineGap: 0, unitsPerEm: 1 };
    },
  };
}
