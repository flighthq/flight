import { createMatrix, createRectangle, createVector2 } from '@flighthq/geometry/contract';

import { computeRasterOrigin, computeRasterPixelRatio, computeRasterRectangle } from './raster.ts';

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

describe('computeRasterRectangle', () => {
  it('grows fractional bounds outward to whole raster pixels', () => {
    const out = createRectangle();
    computeRasterRectangle(out, createRectangle(0.5, 0.25, 10, 2), 1.5);
    // Device span x 0.75..15.75 grows to 0..16, y 0.375..3.375 to 0..4.
    expect(out.x).toBe(0);
    expect(out.y).toBe(0);
    expect(out.width * 1.5).toBe(16);
    expect(out.height * 1.5).toBe(4);
  });

  it('keeps bounds already on the pixel grid unchanged', () => {
    const out = createRectangle();
    computeRasterRectangle(out, createRectangle(2, 3, 10, 4), 2);
    expect([out.x, out.y, out.width, out.height]).toEqual([2, 3, 10, 4]);
  });

  it('is safe when out aliases the bounds', () => {
    const bounds = createRectangle(10.5, 0, 20, 2);
    computeRasterRectangle(bounds, bounds, 1);
    expect([bounds.x, bounds.y, bounds.width, bounds.height]).toEqual([10, 0, 21, 2]);
  });
});
