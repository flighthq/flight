import { createMatrix, createRectangle, createVector2 } from '@flighthq/geometry/contract';

import {
  computeRasterOrigin,
  computeRasterPixelRatio,
  computeRasterPixelScale,
  computeRasterRectangle,
} from './raster.ts';

describe('computeRasterOrigin', () => {
  it('snaps a translated raster to whole display pixels', () => {
    const out = createVector2();
    computeRasterOrigin(out, createMatrix(1, 0, 0, 1, 0.3, 4.7), createRectangle(10, 0, 21, 2), 2);
    // 10.3 and 4.7 at ratio 2 are device 20.6 and 9.4, which round to 21 and 9.
    expect([out.x, out.y]).toEqual([10.5, 4.5]);
  });

  it('maps a scaled raster without snapping', () => {
    const out = createVector2();
    computeRasterOrigin(out, createMatrix(2, 0, 0, 2, 0.3, 0.3), createRectangle(1, 1, 4, 4), 1);
    expect([out.x, out.y]).toEqual([2.3, 2.3]);
  });
});

describe('computeRasterPixelRatio', () => {
  it('follows the display unless a fixed scale is valid', () => {
    expect(computeRasterPixelRatio('display', 3, 2)).toBe(2);
    expect(computeRasterPixelRatio('fixed', 3, 2)).toBe(3);
    expect(computeRasterPixelRatio('fixed', 0, 2)).toBe(2);
    expect(computeRasterPixelRatio('fixed', Number.NaN, 2)).toBe(2);
  });
});

describe('computeRasterPixelScale', () => {
  function scale(
    mode: 'display' | 'fixed' | 'screen',
    rasterScale: number,
    [a, b, c, d]: [number, number, number, number],
    maxDimension: number,
  ): [number, number] {
    const out = createVector2();
    computeRasterPixelScale(
      out,
      mode,
      rasterScale,
      createMatrix(a, b, c, d, 40, 30),
      2,
      createRectangle(0, 0, 100, 50),
      maxDimension,
    );
    return [out.x, out.y];
  }

  it('follows the on-screen scale on each axis under screen', () => {
    // A 3x by 0.5x transform at a 2x display rasterizes at 6 and 1 pixels per unit.
    expect(scale('screen', 1, [3, 0, 0, 0.5], 0)).toEqual([6, 1]);
    // A rotation keeps each axis length: a quarter turn of a 4x scale is still 4x on both.
    expect(scale('screen', 1, [0, 4, -4, 0], 0)).toEqual([8, 8]);
  });

  it('uses the mode ratio on both axes outside screen', () => {
    expect(scale('display', 5, [3, 0, 0, 0.5], 0)).toEqual([2, 2]);
    expect(scale('fixed', 5, [3, 0, 0, 0.5], 0)).toEqual([5, 5]);
  });

  it('falls back to the display ratio for a degenerate axis', () => {
    expect(scale('screen', 1, [0, 0, 0, 3], 0)).toEqual([2, 6]);
    expect(scale('screen', 1, [NaN, 0, 0, 1], 0)).toEqual([2, 2]);
  });

  it('caps each axis so the raster fits the device texture', () => {
    // 100 x 50 units at 64 per unit would be 6400 by 3200 pixels; a 1026-pixel limit caps x at 10.24 and
    // y at 20.48, leaving room for the whole-pixel growth at each edge.
    expect(scale('screen', 1, [32, 0, 0, 32], 1026)).toEqual([10.24, 20.48]);
    expect(scale('screen', 1, [2, 0, 0, 2], 1026)).toEqual([4, 4]);
  });
});

describe('computeRasterRectangle', () => {
  it('grows each axis to whole pixels at its own ratio', () => {
    const out = createRectangle();
    computeRasterRectangle(out, createRectangle(0.5, 0.5, 10, 2), 3, 0.5);
    // x: 1.5..31.5 grows to 1..32 (31 pixels); y: 0.25..1.25 grows to 0..2 (2 pixels).
    expect([out.width * 3, out.height * 0.5]).toEqual([31, 2]);
    expect([out.x * 3, out.y * 0.5]).toEqual([1, 0]);
  });

  it('grows fractional bounds outward to whole raster pixels', () => {
    const out = createRectangle();
    computeRasterRectangle(out, createRectangle(0.5, 0.25, 10, 2), 1.5, 1.5);
    // Device span x 0.75..15.75 grows to 0..16, y 0.375..3.375 to 0..4.
    expect(out.x).toBe(0);
    expect(out.y).toBe(0);
    expect(out.width * 1.5).toBe(16);
    expect(out.height * 1.5).toBe(4);
  });

  it('keeps bounds already on the pixel grid unchanged', () => {
    const out = createRectangle();
    computeRasterRectangle(out, createRectangle(2, 3, 10, 4), 2, 2);
    expect([out.x, out.y, out.width, out.height]).toEqual([2, 3, 10, 4]);
  });

  it('is safe when out aliases the bounds', () => {
    const bounds = createRectangle(10.5, 0, 20, 2);
    computeRasterRectangle(bounds, bounds, 1, 1);
    expect([bounds.x, bounds.y, bounds.width, bounds.height]).toEqual([10, 0, 21, 2]);
  });
});
