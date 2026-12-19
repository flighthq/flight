import type { AlphaType } from '@flighthq/texture/contract';

import { invalidateBitmap } from './bitmap.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';

/**
 * Copies straight RGB from source and multiplies its alpha by mask alpha, rounded
 * to the nearest byte. All three rectangles align at their top-left corners.
 * Either input can overlap the destination.
 */
export function combineBitmapAlphaMask(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  mask: Readonly<BitmapRegion>,
): void {
  apply(dest, source, 'mask', mask);
}

/** Source-over for premultiplied regions. An opaque destination ignores stored alpha and writes 255. */
export function compositePremultipliedBitmapRegion(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  opaqueDestination: boolean,
): void {
  apply(dest, source, opaqueDestination ? 'overOpaque' : 'over', null);
}

/**
 * Copies the common area. 'premultiplied' multiplies straight RGB by alpha, 'straight'
 * unpremultiplies, and 'opaque' preserves RGB and forces alpha to 255. The caller selects
 * the conversion independently of whole-bitmap metadata, which is unchanged.
 * Overlapping regions read the original pixels.
 */
export function copyBitmapRegionWithAlpha(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  target: AlphaType,
): void {
  apply(dest, source, target, null);
}

function apply(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  op: AlphaType | 'over' | 'overOpaque' | 'mask',
  mask: Readonly<BitmapRegion> | null,
): void {
  let x = Math.max(0, -dest.x, -source.x);
  let y = Math.max(0, -dest.y, -source.y);
  let right = Math.min(dest.width, source.width, dest.bitmap.width - dest.x, source.bitmap.width - source.x);
  let bottom = Math.min(dest.height, source.height, dest.bitmap.height - dest.y, source.bitmap.height - source.y);
  if (mask) {
    x = Math.max(x, -mask.x);
    y = Math.max(y, -mask.y);
    right = Math.min(right, mask.width, mask.bitmap.width - mask.x);
    bottom = Math.min(bottom, mask.height, mask.bitmap.height - mask.y);
  }
  if (right <= x || bottom <= y) return;
  const data = dest.bitmap.data;
  const input = readRows(source, data, x, y, right - x, bottom - y);
  const coverage = mask && readRows(mask, data, x, y, right - x, bottom - y);
  const from = CHANNEL_OFFSETS[source.bitmap.format];
  const to = CHANNEL_OFFSETS[dest.bitmap.format];
  for (let py = y; py < bottom; py++) {
    let si = input.start + (py - y) * input.stride;
    let mi = coverage ? coverage.start + (py - y) * coverage.stride : 0;
    let di = ((dest.y + py) * dest.bitmap.width + dest.x + x) * 4;
    for (let px = x; px < right; px++, si += 4, mi += 4, di += 4) {
      const a = input.data[si + 3];
      for (let c = 0; c < 3; c++) {
        const value = input.data[si + from[c]];
        const d = di + to[c];
        switch (op) {
          case 'premultiplied':
            data[d] = Math.round((value * a) / 255);
            break;
          case 'straight':
            data[d] = a === 0 ? 0 : Math.min(255, Math.round((value * 255) / a));
            break;
          case 'over':
          case 'overOpaque':
            data[d] = Math.min(255, value + Math.round((data[d] * (255 - a)) / 255));
            break;
          default:
            data[d] = value;
        }
      }
      if (coverage) data[di + 3] = Math.round((a * coverage.data[mi + 3]) / 255);
      else if (op === 'opaque' || op === 'overOpaque') data[di + 3] = 255;
      else if (op === 'over') data[di + 3] = a + Math.round((data[di + 3] * (255 - a)) / 255);
      else data[di + 3] = a;
    }
  }
  invalidateBitmap(dest.bitmap);
}

// Different typed-array views can alias the same allocation. Snapshot just the clipped rows.
function readRows(
  region: Readonly<BitmapRegion>,
  out: Uint8Array,
  x: number,
  y: number,
  width: number,
  height: number,
) {
  const data = region.bitmap.data;
  const stride = region.bitmap.width * 4;
  const start = (region.y + y) * stride + (region.x + x) * 4;
  if (data.buffer !== out.buffer) return { data, start, stride };
  const rowSize = width * 4;
  const copy = new Uint8Array(rowSize * height);
  for (let row = 0; row < height; row++) {
    const i = start + row * stride;
    copy.set(data.subarray(i, i + rowSize), row * rowSize);
  }
  return { data: copy, start: 0, stride: rowSize };
}
