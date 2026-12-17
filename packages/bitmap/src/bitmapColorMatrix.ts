import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';

// 4×5 color matrices are row-major: 4 rows (R, G, B, A output), each with 5
// columns (R, G, B, A multipliers + a constant offset in 0..255 units).

/**
 * Writes a brightness color matrix into `out` (length 20). Multiplies RGB by
 * `amount` (CSS `brightness()` semantics): 1 is identity, 0 is black, >1 brightens.
 */
export function buildBitmapBrightnessColorMatrix(out: number[], amount: number): void {
  setColorMatrix(out, amount, 0, 0, 0, 0, 0, amount, 0, 0, 0, 0, 0, amount, 0, 0, 0, 0, 0, 1, 0);
}

/**
 * Writes a contrast color matrix into `out` (length 20). Scales RGB around the
 * midpoint (CSS `contrast()` semantics): 1 is identity, 0 is flat grey, >1 raises
 * contrast.
 */
export function buildBitmapContrastColorMatrix(out: number[], amount: number): void {
  const t = 127.5 * (1 - amount);
  setColorMatrix(out, amount, 0, 0, 0, t, 0, amount, 0, 0, t, 0, 0, amount, 0, t, 0, 0, 0, 1, 0);
}

/**
 * Writes a grayscale color matrix into `out` (length 20). Equivalent to
 * `buildBitmapSaturationColorMatrix(out, 0)`; uses the W3C luma coefficients.
 */
export function buildBitmapGrayscaleColorMatrix(out: number[]): void {
  buildBitmapSaturationColorMatrix(out, 0);
}

/**
 * Writes a hue-rotation color matrix into `out` (length 20). `degrees` rotates
 * hue around the luma axis (CSS `hue-rotate()` semantics, W3C coefficients).
 * 0° is identity; 180° inverts hue; values outside 0..360 wrap naturally.
 */
export function buildBitmapHueRotationColorMatrix(out: number[], degrees: number): void {
  const radians = (degrees * Math.PI) / 180;
  const c = Math.cos(radians);
  const s = Math.sin(radians);
  setColorMatrix(
    out,
    0.213 + c * 0.787 - s * 0.213,
    0.715 - c * 0.715 - s * 0.715,
    0.072 - c * 0.072 + s * 0.928,
    0,
    0,
    0.213 - c * 0.213 + s * 0.143,
    0.715 + c * 0.285 + s * 0.14,
    0.072 - c * 0.072 - s * 0.283,
    0,
    0,
    0.213 - c * 0.213 - s * 0.787,
    0.715 - c * 0.715 + s * 0.715,
    0.072 + c * 0.928 + s * 0.072,
    0,
    0,
    0,
    0,
    0,
    1,
    0,
  );
}

/**
 * Writes an invert color matrix into `out` (length 20). Inverts RGB
 * (`255 - channel`); alpha is preserved.
 */
export function buildBitmapInvertColorMatrix(out: number[]): void {
  setColorMatrix(out, -1, 0, 0, 0, 255, 0, -1, 0, 0, 255, 0, 0, -1, 0, 255, 0, 0, 0, 1, 0);
}

/**
 * Writes a saturation color matrix into `out` (length 20). `amount` is 1 for
 * identity, 0 for grayscale, >1 for oversaturated (CSS `saturate()` semantics,
 * W3C luma coefficients).
 */
export function buildBitmapSaturationColorMatrix(out: number[], amount: number): void {
  const inv = 1 - amount;
  const r = LUMA_R * inv;
  const g = LUMA_G * inv;
  const b = LUMA_B * inv;
  setColorMatrix(out, r + amount, g, b, 0, 0, r, g + amount, b, 0, 0, r, g, b + amount, 0, 0, 0, 0, 0, 1, 0);
}

/**
 * Writes a sepia color matrix into `out` (length 20), matching CSS `sepia(1)`.
 */
export function buildBitmapSepiaColorMatrix(out: number[]): void {
  setColorMatrix(out, 0.393, 0.769, 0.189, 0, 0, 0.349, 0.686, 0.168, 0, 0, 0.272, 0.534, 0.131, 0, 0, 0, 0, 0, 1, 0);
}

/**
 * Applies a 4×5 color matrix to `source` and writes into `out`.
 * `out` must be at least `source.width * source.height * 4` bytes.
 *
 * Safe to pass `source.bitmap.data` as `out` when the region covers the
 * full bitmap — each pixel's input channels are read before any channel
 * of that pixel is written.
 */
export function colorMatrixBitmap(out: Uint8Array, source: Readonly<BitmapRegion>, matrix: ArrayLike<number>): void {
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  if (matrix.length < 20) throw new Error('Color matrix filter requires 20 values');

  for (let py = 0; py < source.height; py++) {
    const sourceY = source.y + py;
    if (sourceY < 0 || sourceY >= source.bitmap.height) continue;
    for (let px = 0; px < source.width; px++) {
      const sourceX = source.x + px;
      if (sourceX < 0 || sourceX >= source.bitmap.width) continue;
      const si = (sourceY * source.bitmap.width + sourceX) * 4;
      const di = (py * source.width + px) * 4;
      const r = source.bitmap.data[si + sourceOffsets[0]];
      const g = source.bitmap.data[si + 1];
      const b = source.bitmap.data[si + sourceOffsets[2]];
      const a = source.bitmap.data[si + 3];
      out[di] = clampByte(r * matrix[0] + g * matrix[1] + b * matrix[2] + a * matrix[3] + matrix[4]);
      out[di + 1] = clampByte(r * matrix[5] + g * matrix[6] + b * matrix[7] + a * matrix[8] + matrix[9]);
      out[di + 2] = clampByte(r * matrix[10] + g * matrix[11] + b * matrix[12] + a * matrix[13] + matrix[14]);
      out[di + 3] = clampByte(r * matrix[15] + g * matrix[16] + b * matrix[17] + a * matrix[18] + matrix[19]);
    }
  }
}

/**
 * Composes two 4×5 color matrices into `out` (length 20): the result applies
 * `first`, then `second`. `out` must not alias `first` or `second`.
 */
export function concatBitmapColorMatrix(
  out: number[],
  first: ReadonlyArray<number>,
  second: ReadonlyArray<number>,
): void {
  for (let row = 0; row < 4; row++) {
    for (let col = 0; col < 5; col++) {
      let sum = col === 4 ? second[row * 5 + 4] : 0;
      for (let k = 0; k < 4; k++) {
        sum += second[row * 5 + k] * (col === 4 ? first[k * 5 + 4] : first[k * 5 + col]);
      }
      out[row * 5 + col] = sum;
    }
  }
}

/**
 * Writes the identity color matrix into `out` (length 20).
 */
export function setBitmapColorMatrixIdentity(out: number[]): void {
  setColorMatrix(out, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0);
}

// W3C luma coefficients (matching CSS saturate/grayscale), so the CPU result
// agrees with the eventual CSS filter backend.
const LUMA_R = 0.213;
const LUMA_G = 0.715;
const LUMA_B = 0.072;

function clampByte(value: number): number {
  return Math.max(0, Math.min(255, Math.round(value)));
}

function setColorMatrix(out: number[], ...values: number[]): void {
  for (let i = 0; i < 20; i++) out[i] = values[i];
}
