import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';

/**
 * Pixelates (mosaics) `source` into `out`: the region is divided into
 * `blockSize × blockSize` cells, each cell is averaged, and every output pixel
 * in the cell takes that average color. `blockSize` is clamped to at least 1
 * (a no-op copy at 1). Edge cells are clipped to the region.
 *
 * `out` must be at least `source.width * source.height * 4` bytes. Safe to pass
 * `source.bitmap.data` as `out` for a full-bitmap region — each cell is fully
 * read before it is written, and cells do not overlap.
 */
export function pixelateBitmap(out: Uint8Array, source: Readonly<BitmapRegion>, blockSize: number): void {
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const block = Math.max(1, Math.round(blockSize));
  const w = source.width;
  const h = source.height;
  const bitmapWidth = source.bitmap.width;
  const bitmapHeight = source.bitmap.height;
  const data = source.bitmap.data;

  for (let by = 0; by < h; by += block) {
    const yEnd = Math.min(by + block, h);
    for (let bx = 0; bx < w; bx += block) {
      const xEnd = Math.min(bx + block, w);
      let r = 0;
      let g = 0;
      let b = 0;
      let a = 0;
      let count = 0;
      for (let py = by; py < yEnd; py++) {
        const sy = source.y + py;
        if (sy < 0 || sy >= bitmapHeight) continue;
        for (let px = bx; px < xEnd; px++) {
          const sx = source.x + px;
          if (sx < 0 || sx >= bitmapWidth) continue;
          const si = (sy * bitmapWidth + sx) * 4;
          r += data[si + sourceOffsets[0]];
          g += data[si + 1];
          b += data[si + sourceOffsets[2]];
          a += data[si + 3];
          count++;
        }
      }
      if (count === 0) continue;
      const ar = Math.round(r / count);
      const ag = Math.round(g / count);
      const ab = Math.round(b / count);
      const aa = Math.round(a / count);
      for (let py = by; py < yEnd; py++) {
        for (let px = bx; px < xEnd; px++) {
          const di = (py * w + px) * 4;
          out[di] = ar;
          out[di + 1] = ag;
          out[di + 2] = ab;
          out[di + 3] = aa;
        }
      }
    }
  }
}
