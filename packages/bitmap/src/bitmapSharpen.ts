import { boxBlurBitmap } from './bitmapBlur.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion, BitmapSharpenOptions } from './types.ts';

/**
 * Sharpens `source` into `out` using an unsharp mask: it blurs the source, then
 * adds back `amount × (source − blurred)` so edges are accentuated. This is the
 * radius-based sharpen photo tools use; a fixed 3×3 sharpen is also available
 * via `convolveBitmap`.
 *
 * `scratch` is ping-pong scratch, at least `source.width * source.height * 4`
 * bytes; its contents are undefined after the call. Alpha is left as the source
 * alpha (only RGB is sharpened).
 *
 * `out` must NOT alias `source.bitmap.data`: `out` holds the blurred image
 * while the original source pixels are read again to form the mask.
 */
export function sharpenBitmap(
  out: Uint8Array,
  scratch: Uint8Array,
  source: Readonly<BitmapRegion>,
  options: Readonly<BitmapSharpenOptions> = {},
): void {
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const amount = options.amount ?? 1;
  boxBlurBitmap(out, scratch, source, {
    radiusX: options.radiusX ?? 2,
    radiusY: options.radiusY ?? 2,
    passes: options.passes ?? 1,
  });

  const w = source.width;
  const h = source.height;
  const bitmapWidth = source.bitmap.width;
  const bitmapHeight = source.bitmap.height;
  const data = source.bitmap.data;
  for (let py = 0; py < h; py++) {
    const sy = source.y + py;
    if (sy < 0 || sy >= bitmapHeight) continue;
    for (let px = 0; px < w; px++) {
      const sx = source.x + px;
      if (sx < 0 || sx >= bitmapWidth) continue;
      const si = (sy * bitmapWidth + sx) * 4;
      const di = (py * w + px) * 4;
      const r = data[si + sourceOffsets[0]];
      const g = data[si + 1];
      const b = data[si + sourceOffsets[2]];
      out[di] = clampByte(r + amount * (r - out[di]));
      out[di + 1] = clampByte(g + amount * (g - out[di + 1]));
      out[di + 2] = clampByte(b + amount * (b - out[di + 2]));
      out[di + 3] = data[si + 3];
    }
  }
}

function clampByte(value: number): number {
  return Math.max(0, Math.min(255, Math.round(value)));
}
