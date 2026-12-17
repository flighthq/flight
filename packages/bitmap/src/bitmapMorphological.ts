import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';

/**
 * Applies morphological dilation to `source`, writing into `out`. Each output
 * channel is the maximum of that channel over the `(2 * radius + 1)²`
 * neighbourhood; all four channels (RGBA) are dilated independently.
 *
 * Dilation expands bright regions and thickens shapes. It is the dual of
 * `erodeBitmap` — applying erosion then dilation gives a morphological opening,
 * the reverse gives a closing.
 *
 * `out` must be at least `source.width * source.height * 4` bytes and must NOT
 * alias `source.bitmap.data` — each output pixel reads a neighbourhood of
 * source pixels.
 */
export function dilateBitmap(out: Uint8Array, source: Readonly<BitmapRegion>, radius: number): void {
  applyMorphological(out, source, radius, true);
}

/**
 * Applies morphological erosion to `source`, writing into `out`. Each output
 * channel is the minimum of that channel over the `(2 * radius + 1)²`
 * neighbourhood; all four channels (RGBA) are eroded independently.
 *
 * Erosion shrinks bright regions and thins shapes. It is the dual of
 * `dilateBitmap`.
 *
 * `out` must be at least `source.width * source.height * 4` bytes and must NOT
 * alias `source.bitmap.data` — each output pixel reads a neighbourhood of
 * source pixels.
 */
export function erodeBitmap(out: Uint8Array, source: Readonly<BitmapRegion>, radius: number): void {
  applyMorphological(out, source, radius, false);
}

function applyMorphological(out: Uint8Array, source: Readonly<BitmapRegion>, radius: number, dilate: boolean): void {
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const r = Math.max(0, Math.round(radius));
  const w = source.width;
  const h = source.height;
  const bitmapWidth = source.bitmap.width;
  const bitmapHeight = source.bitmap.height;
  const data = source.bitmap.data;
  const identity = dilate ? 0 : 255;

  for (let py = 0; py < h; py++) {
    for (let px = 0; px < w; px++) {
      let vR = identity;
      let vG = identity;
      let vB = identity;
      let vA = identity;
      for (let ky = -r; ky <= r; ky++) {
        const sy = Math.max(0, Math.min(bitmapHeight - 1, source.y + py + ky));
        for (let kx = -r; kx <= r; kx++) {
          const sx = Math.max(0, Math.min(bitmapWidth - 1, source.x + px + kx));
          const si = (sy * bitmapWidth + sx) * 4;
          if (dilate) {
            if (data[si + sourceOffsets[0]] > vR) vR = data[si + sourceOffsets[0]];
            if (data[si + 1] > vG) vG = data[si + 1];
            if (data[si + sourceOffsets[2]] > vB) vB = data[si + sourceOffsets[2]];
            if (data[si + 3] > vA) vA = data[si + 3];
          } else {
            if (data[si + sourceOffsets[0]] < vR) vR = data[si + sourceOffsets[0]];
            if (data[si + 1] < vG) vG = data[si + 1];
            if (data[si + sourceOffsets[2]] < vB) vB = data[si + sourceOffsets[2]];
            if (data[si + 3] < vA) vA = data[si + 3];
          }
        }
      }
      const di = (py * w + px) * 4;
      out[di] = vR;
      out[di + 1] = vG;
      out[di + 2] = vB;
      out[di + 3] = vA;
    }
  }
}
