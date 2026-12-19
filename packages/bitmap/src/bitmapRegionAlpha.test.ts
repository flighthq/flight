import { createBitmap } from './bitmap.ts';
import { getBitmapPixel, setBitmapPixel } from './bitmapPixel.ts';
import { createBitmapRegion } from './bitmapRegion.ts';
import {
  combineBitmapAlphaMask,
  compositePremultipliedBitmapRegion,
  copyBitmapRegionWithAlpha,
} from './bitmapRegionAlpha.ts';

function row(...pixels: number[]) {
  const bitmap = createBitmap(pixels.length, 1);
  pixels.forEach((color, x) => setBitmapPixel(bitmap, x, 0, color));
  return createBitmapRegion(bitmap);
}

function colors({ bitmap }: ReturnType<typeof row>) {
  return Array.from({ length: bitmap.width }, (_, x) => getBitmapPixel(bitmap, x, 0) >>> 0);
}

describe('combineBitmapAlphaMask', () => {
  it('multiplies alpha and keeps source color', () => {
    const dest = row(0, 0, 1);
    combineBitmapAlphaMask(dest, row(0x12345680, 0xabcdef00), row(0xffffff80, 0xffffffff));
    expect(colors(dest)).toEqual([0x12345640, 0xabcdef00, 1]);
  });
  it('clips the mask and source in common coordinates with different strides', () => {
    const dest = row(1, 2, 3);
    const source = row(0x11223380, 0xaabbcc80, 0x445566ff);
    const mask = { ...row(0x20, 0x80), x: -1, width: 3 };
    combineBitmapAlphaMask(dest, source, mask);
    expect(colors(dest)).toEqual([1, 0xaabbcc10, 0x44556680]);
  });
  it('snapshots either or both inputs when they alias the output', () => {
    for (const flags of [1, 2, 3]) {
      const make = () => row(0x11223380, 0x44556640, 0);
      const dest = make();
      combineBitmapAlphaMask({ ...dest, x: 1 }, flags & 1 ? dest : make(), flags & 2 ? dest : make());
      expect(colors(dest)).toEqual([0x11223380, 0x11223340, 0x44556610]);
      combineBitmapAlphaMask(dest, dest, dest);
      expect(colors(dest)).toEqual([0x11223340, 0x11223310, 0x44556601]);
    }
  });
});

describe('compositePremultipliedBitmapRegion', () => {
  it('uses premultiplied channels and optionally treats the destination as opaque', () => {
    for (const opaque of [false, true]) {
      const dest = row(0x00004040);
      compositePremultipliedBitmapRegion(dest, row(0x80000080), opaque);
      expect(colors(dest)).toEqual([opaque ? 0x800020ff : 0x800020a0]);
    }
  });
  it('keeps overlapping inputs intact', () => {
    const source = row(0x80000080, 0x00004040, 0);
    compositePremultipliedBitmapRegion({ ...source, x: 1 }, source, false);
    expect(colors(source)).toEqual([0x80000080, 0x800020a0, 0x00004040]);
    compositePremultipliedBitmapRegion(source, source, false);
    expect(colors(source)[0]).toBe(0xc00000c0);
  });
});

describe('copyBitmapRegionWithAlpha', () => {
  it('converts both ways across BGRA storage and clips without changing whole-image metadata', () => {
    const source = row(0xff804080, 0xaabbcc00);
    const dest = row(0, 0, 0);
    dest.bitmap.format = 'bgra8unorm';
    dest.x = 1;
    copyBitmapRegionWithAlpha(dest, source, 'premultiplied');
    expect(colors(dest)).toEqual([0, 0x80402080, 0]);
    expect(dest.bitmap.alphaType).toBe('straight');
    const result = row(0, 0);
    copyBitmapRegionWithAlpha(result, dest, 'straight');
    expect(colors(result)).toEqual([0xff804080, 0]);
    copyBitmapRegionWithAlpha(result, source, 'opaque');
    expect(colors(result)).toEqual([0xff8040ff, 0xaabbccff]);
  });
  it('reads shifted overlaps and exact aliases before writing', () => {
    const source = row(0xff000080, 0x00800080, 0);
    copyBitmapRegionWithAlpha({ ...source, x: 1 }, source, 'premultiplied');
    expect(colors(source)).toEqual([0xff000080, 0x80000080, 0x00400080]);
    copyBitmapRegionWithAlpha(source, source, 'straight');
    expect(colors(source)).toEqual([0xff000080, 0xff000080, 0x00800080]);
  });
});
