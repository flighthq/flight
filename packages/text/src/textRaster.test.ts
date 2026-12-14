import { describe, expect, it } from 'vitest';

import { computeTextRasterPixelRatio } from './textRaster.ts';

describe('computeTextRasterPixelRatio', () => {
  it('follows the display unless a fixed scale is valid', () => {
    expect(computeTextRasterPixelRatio('display', 3, 2)).toBe(2);
    expect(computeTextRasterPixelRatio('fixed', 3, 2)).toBe(3);
    expect(computeTextRasterPixelRatio('fixed', 0, 2)).toBe(2);
    expect(computeTextRasterPixelRatio('fixed', Number.NaN, 2)).toBe(2);
  });
});
