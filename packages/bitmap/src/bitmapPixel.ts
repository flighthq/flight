import { invalidateBitmap } from './bitmap.ts';
import type { ImageChannel } from './bitmapImageChannel.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { Bitmap } from './types.ts';

// W3C luma coefficients for perceptual luminance (same as CSS saturate/grayscale).
const LUMA_R = 0.2126;
const LUMA_G = 0.7152;
const LUMA_B = 0.0722;

export function getBitmapPixel(source: Readonly<Bitmap>, x: number, y: number): number {
  const sourceOffsets = CHANNEL_OFFSETS[source.format];
  const i = (y * source.width + x) * 4;
  return (
    ((source.data[i + sourceOffsets[0]] << 24) |
      (source.data[i + 1] << 16) |
      (source.data[i + sourceOffsets[2]] << 8) |
      source.data[i + 3]) >>>
    0
  );
}

export function getBitmapPixelChannel(source: Readonly<Bitmap>, x: number, y: number, channel: ImageChannel): number {
  const sourceOffsets = CHANNEL_OFFSETS[source.format];
  return source.data[(y * source.width + x) * 4 + sourceOffsets[channel]];
}

export function getBitmapPixelLuminance(source: Readonly<Bitmap>, x: number, y: number): number {
  const sourceOffsets = CHANNEL_OFFSETS[source.format];
  const i = (y * source.width + x) * 4;
  return Math.round(
    source.data[i + sourceOffsets[0]] * LUMA_R +
      source.data[i + 1] * LUMA_G +
      source.data[i + sourceOffsets[2]] * LUMA_B,
  );
}

export function getBitmapPixelRgb(source: Readonly<Bitmap>, x: number, y: number): number {
  const sourceOffsets = CHANNEL_OFFSETS[source.format];
  const i = (y * source.width + x) * 4;
  return (
    ((source.data[i + sourceOffsets[0]] << 16) | (source.data[i + 1] << 8) | source.data[i + sourceOffsets[2]]) >>> 0
  );
}

/** Writes `color`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`), to pixel (`x`, `y`). */
export function setBitmapPixel(out: Bitmap, x: number, y: number, color: number): void {
  const outOffsets = CHANNEL_OFFSETS[out.format];
  const i = (y * out.width + x) * 4;
  out.data[i + outOffsets[0]] = (color >>> 24) & 0xff;
  out.data[i + 1] = (color >> 16) & 0xff;
  out.data[i + outOffsets[2]] = (color >> 8) & 0xff;
  out.data[i + 3] = color & 0xff;
  invalidateBitmap(out);
}

/**
 * Writes the red, green and blue of `color`, a 24-bit 0xRRGGBB value, to pixel (`x`, `y`), keeping the
 * pixel's alpha. `getColorRgb` from `@flighthq/color` takes the 0xRRGGBB part of a packed 0xRRGGBBAA color.
 */
export function setBitmapPixelRgb(out: Bitmap, x: number, y: number, color: number): void {
  const outOffsets = CHANNEL_OFFSETS[out.format];
  const i = (y * out.width + x) * 4;
  out.data[i + outOffsets[0]] = (color >> 16) & 0xff;
  out.data[i + 1] = (color >> 8) & 0xff;
  out.data[i + outOffsets[2]] = color & 0xff;
  invalidateBitmap(out);
}
