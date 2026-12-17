import { invalidateBitmap } from './bitmap.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';

/**
 * Remaps each color channel of `source` independently through a 256-entry
 * lookup table, writing into `dest`. Each table is indexed by the 0..255 input
 * channel value and supplies the 0..255 output value; a `null` table leaves
 * that channel unchanged. The remapped size is the overlap of the two regions.
 *
 * This is the building block for levels, curves, gamma, posterize, and
 * per-channel inversion. Unlike Flash's 32-bit-summing `paletteMap`, the
 * channels are mapped independently, which is what level/curve adjustments
 * need; build a table once and reuse it across frames.
 *
 * Safe to pass the same bitmap and region in `dest` and `source` — each
 * pixel's channels are read before any channel of that pixel is written.
 */
export function applyBitmapPaletteMap(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  redMap: ArrayLike<number> | null,
  greenMap: ArrayLike<number> | null,
  blueMap: ArrayLike<number> | null,
  alphaMap: ArrayLike<number> | null,
): void {
  const destOffsets = CHANNEL_OFFSETS[dest.bitmap.format];
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const w = Math.min(dest.width, source.width);
  const h = Math.min(dest.height, source.height);
  const sd = source.bitmap.data;
  const dd = dest.bitmap.data;
  for (let py = 0; py < h; py++) {
    const sy = source.y + py;
    const dy = dest.y + py;
    if (sy < 0 || sy >= source.bitmap.height || dy < 0 || dy >= dest.bitmap.height) continue;
    for (let px = 0; px < w; px++) {
      const sx = source.x + px;
      const dx = dest.x + px;
      if (sx < 0 || sx >= source.bitmap.width || dx < 0 || dx >= dest.bitmap.width) continue;
      const si = (sy * source.bitmap.width + sx) * 4;
      const di = (dy * dest.bitmap.width + dx) * 4;
      const r = sd[si + sourceOffsets[0]];
      const g = sd[si + 1];
      const b = sd[si + sourceOffsets[2]];
      const a = sd[si + 3];
      dd[di + destOffsets[0]] = redMap ? redMap[r] : r;
      dd[di + 1] = greenMap ? greenMap[g] : g;
      dd[di + destOffsets[2]] = blueMap ? blueMap[b] : b;
      dd[di + 3] = alphaMap ? alphaMap[a] : a;
    }
  }
  invalidateBitmap(dest.bitmap);
}
