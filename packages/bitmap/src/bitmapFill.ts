import { invalidateBitmap } from './bitmap.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { Bitmap, BitmapRegion } from './types.ts';

let _floodFillVisited: Uint8Array | null = null;

/**
 * Fills the rectangular `dest` region with `color`, a packed 0xRRGGBBAA color
 * (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). Pixels of the region that fall outside the bitmap are skipped.
 */
export function fillBitmapRectangle(dest: Readonly<BitmapRegion>, color: number): void {
  const bitmapOffsets = CHANNEL_OFFSETS[dest.bitmap.format];
  const r = (color >>> 24) & 0xff;
  const g = (color >> 16) & 0xff;
  const b = (color >> 8) & 0xff;
  const a = color & 0xff;
  const bitmap = dest.bitmap;
  const data = bitmap.data;
  const x0 = Math.max(dest.x, 0);
  const x1 = Math.min(dest.x + dest.width, bitmap.width);
  const y0 = Math.max(dest.y, 0);
  const y1 = Math.min(dest.y + dest.height, bitmap.height);
  if (x1 > x0 && y1 > y0) {
    // The first clipped row is written pixel by pixel; every other row copies it.
    const first = (y0 * bitmap.width + x0) * 4;
    const bytes = (x1 - x0) * 4;
    for (let i = first; i < first + bytes; i += 4) {
      data[i + bitmapOffsets[0]] = r;
      data[i + 1] = g;
      data[i + bitmapOffsets[2]] = b;
      data[i + 3] = a;
    }
    for (let y = y0 + 1; y < y1; y++) {
      const start = (y * bitmap.width + x0) * 4;
      data.copyWithin(start, first, first + bytes);
    }
  }
  invalidateBitmap(bitmap);
}

/**
 * Flood-fills a connected region of `out` starting at `(x, y)` with `color`, a packed 0xRRGGBBAA
 * color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). Uses a module-level visited buffer that grows as needed and is
 * reused across calls.
 */
export function floodFillBitmap(out: Bitmap, x: number, y: number, color: number): void {
  const outOffsets = CHANNEL_OFFSETS[out.format];
  if (x < 0 || x >= out.width || y < 0 || y >= out.height) return;

  const fillR = (color >>> 24) & 0xff;
  const fillG = (color >> 16) & 0xff;
  const fillB = (color >> 8) & 0xff;
  const fillA = color & 0xff;

  const targetI = (y * out.width + x) * 4;
  const targetR = out.data[targetI + outOffsets[0]];
  const targetG = out.data[targetI + 1];
  const targetB = out.data[targetI + outOffsets[2]];
  const targetA = out.data[targetI + 3];

  if (targetR === fillR && targetG === fillG && targetB === fillB && targetA === fillA) return;

  const needed = out.width * out.height;
  if (_floodFillVisited === null || _floodFillVisited.length < needed) {
    _floodFillVisited = new Uint8Array(needed);
  } else {
    _floodFillVisited.fill(0, 0, needed);
  }
  const visited = _floodFillVisited;

  const stack: number[] = [x + y * out.width];

  while (stack.length > 0) {
    const idx = stack.pop()!;
    if (visited[idx]) continue;
    visited[idx] = 1;

    const px = idx % out.width;
    const py = Math.floor(idx / out.width);
    const i = idx * 4;

    if (
      out.data[i + outOffsets[0]] !== targetR ||
      out.data[i + 1] !== targetG ||
      out.data[i + outOffsets[2]] !== targetB ||
      out.data[i + 3] !== targetA
    ) {
      continue;
    }

    out.data[i + outOffsets[0]] = fillR;
    out.data[i + 1] = fillG;
    out.data[i + outOffsets[2]] = fillB;
    out.data[i + 3] = fillA;

    if (px > 0) stack.push(idx - 1);
    if (px < out.width - 1) stack.push(idx + 1);
    if (py > 0) stack.push(idx - out.width);
    if (py < out.height - 1) stack.push(idx + out.width);
  }
  invalidateBitmap(out);
}
