import { invalidateBitmap } from './bitmap.ts';
import { CHANNEL_OFFSETS } from './pixelStorage.ts';
import type { BitmapRegion } from './types.ts';
import { BitmapCompositeMode } from './types.ts';

/**
 * Alpha-composites `pixels` over `dest`. `pixels` must be at least
 * `dest.width * dest.height * 4` bytes in row-major RGBA order.
 *
 * `mode` is a BitmapCompositeMode — bitmap's single vocabulary spanning both the color-blend functions
 * (Normal (default), Multiply, Screen, Add, Subtract, Darken, Lighten, Difference, Exclusion, Overlay,
 * HardLight, SoftLight, ColorDodge, ColorBurn, Invert) and the Porter-Duff coverage operators (SourceOver,
 * DestinationOut = erase, DestinationIn = alpha mask, Copy, Clear, Xor, and the atop/in/out set). A
 * color-blend mode composites source-over; a coverage operator applies its factors with a Normal blend. An
 * unknown mode composites source-over.
 */
export function compositeBitmapPixels(
  dest: Readonly<BitmapRegion>,
  pixels: Readonly<Uint8Array>,
  mode: BitmapCompositeMode = BitmapCompositeMode.Normal,
): void {
  const destOffsets = CHANNEL_OFFSETS[dest.bitmap.format];
  for (let py = 0; py < dest.height; py++) {
    const y = dest.y + py;
    if (y < 0 || y >= dest.bitmap.height) continue;
    for (let px = 0; px < dest.width; px++) {
      const x = dest.x + px;
      if (x < 0 || x >= dest.bitmap.width) continue;
      const si = (py * dest.width + px) * 4;
      compositePixelInto(
        dest.bitmap.data,
        destOffsets,
        (y * dest.bitmap.width + x) * 4,
        pixels[si],
        pixels[si + 1],
        pixels[si + 2],
        pixels[si + 3],
        mode,
      );
    }
  }
  invalidateBitmap(dest.bitmap);
}

/**
 * Alpha-composites `source` over `dest`. See `compositeBitmapPixels` for the
 * `mode` semantics.
 */
export function compositeBitmapRegion(
  dest: Readonly<BitmapRegion>,
  source: Readonly<BitmapRegion>,
  mode: BitmapCompositeMode = BitmapCompositeMode.Normal,
): void {
  const sourceOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const destOffsets = CHANNEL_OFFSETS[dest.bitmap.format];
  const sw = Math.min(dest.width, source.width);
  const sh = Math.min(dest.height, source.height);
  for (let py = 0; py < sh; py++) {
    const sourceY = source.y + py;
    const y = dest.y + py;
    if (sourceY < 0 || sourceY >= source.bitmap.height || y < 0 || y >= dest.bitmap.height) continue;
    for (let px = 0; px < sw; px++) {
      const sourceX = source.x + px;
      const x = dest.x + px;
      if (sourceX < 0 || sourceX >= source.bitmap.width || x < 0 || x >= dest.bitmap.width) continue;
      const si = (sourceY * source.bitmap.width + sourceX) * 4;
      compositePixelInto(
        dest.bitmap.data,
        destOffsets,
        (y * dest.bitmap.width + x) * 4,
        source.bitmap.data[si + sourceOffsets[0]],
        source.bitmap.data[si + 1],
        source.bitmap.data[si + sourceOffsets[2]],
        source.bitmap.data[si + 3],
        mode,
      );
    }
  }
  invalidateBitmap(dest.bitmap);
}

/**
 * Copies `source` into `out` in row-major, tightly-packed RGBA order
 * (stride = source.width). `out` must be at least
 * `source.width * source.height * 4` bytes.
 *
 * Safe to pass `source.bitmap.data` as `out` when the region covers the
 * full bitmap (x=0, y=0, width=source.bitmap.width,
 * height=source.bitmap.height).
 */
export function extractBitmapPixels(out: Uint8Array, source: Readonly<BitmapRegion>): void {
  const bitmap = source.bitmap;
  const x0 = Math.max(source.x, 0);
  const x1 = Math.min(source.x + source.width, bitmap.width);
  const y0 = Math.max(source.y, 0);
  const y1 = Math.min(source.y + source.height, bitmap.height);
  const bytes = (x1 - x0) * 4;
  if (bytes <= 0) return;
  for (let y = y0; y < y1; y++) {
    const si = (y * bitmap.width + x0) * 4;
    const di = ((y - source.y) * source.width + (x0 - source.x)) * 4;
    if (bitmap.format === 'bgra8unorm') {
      for (let i = 0; i < bytes; i += 4) {
        const blue = bitmap.data[si + i];
        out[di + i] = bitmap.data[si + i + 2];
        out[di + i + 1] = bitmap.data[si + i + 1];
        out[di + i + 2] = blue;
        out[di + i + 3] = bitmap.data[si + i + 3];
      }
    } else if (di + bytes <= out.length) {
      out.set(bitmap.data.subarray(si, si + bytes), di);
    } else {
      // A short `out` keeps the bytes that fit, as indexed writes past the end are dropped.
      for (let i = 0; i < bytes; i++) out[di + i] = bitmap.data[si + i];
    }
  }
}

/**
 * Copies `source` into `out` as one packed `0xRRGGBBAA` color per pixel
 * (`0xRRGGBBAA` packed colors, the same packing `getBitmapPixel` returns), in row-major order with
 * stride = source.width. `out` must hold at least
 * `source.width * source.height` entries.
 *
 * This is the bulk, color-per-element counterpart to the byte-per-channel
 * `extractBitmapPixels`: use it when you want to read or compare whole
 * regions of colors without reassembling channel bytes.
 */
export function extractBitmapPixels32(out: Uint32Array, source: Readonly<BitmapRegion>): void {
  const bitmapOffsets = CHANNEL_OFFSETS[source.bitmap.format];
  const bitmap = source.bitmap;
  const data = bitmap.data;
  const x0 = Math.max(source.x, 0);
  const x1 = Math.min(source.x + source.width, bitmap.width);
  const y0 = Math.max(source.y, 0);
  const y1 = Math.min(source.y + source.height, bitmap.height);
  if (x1 <= x0) return;
  for (let y = y0; y < y1; y++) {
    let si = (y * bitmap.width + x0) * 4;
    let di = (y - source.y) * source.width + (x0 - source.x);
    for (let x = x0; x < x1; x++, si += 4, di++) {
      out[di] =
        ((data[si + bitmapOffsets[0]] << 24) |
          (data[si + 1] << 16) |
          (data[si + bitmapOffsets[2]] << 8) |
          data[si + 3]) >>>
        0;
    }
  }
}

/**
 * Writes `pixels` into `dest`, overwriting existing content.
 * `pixels` must be at least `dest.width * dest.height * 4` bytes in
 * row-major RGBA order.
 */
export function writeBitmapPixels(dest: Readonly<BitmapRegion>, pixels: Readonly<Uint8Array>): void {
  const bitmap = dest.bitmap;
  const x0 = Math.max(dest.x, 0);
  const x1 = Math.min(dest.x + dest.width, bitmap.width);
  const y0 = Math.max(dest.y, 0);
  const y1 = Math.min(dest.y + dest.height, bitmap.height);
  const bytes = (x1 - x0) * 4;
  if (bytes > 0) {
    for (let y = y0; y < y1; y++) {
      const si = ((y - dest.y) * dest.width + (x0 - dest.x)) * 4;
      const di = (y * bitmap.width + x0) * 4;
      if (bitmap.format === 'bgra8unorm') {
        for (let i = 0; i < bytes; i += 4) {
          const red = pixels[si + i];
          bitmap.data[di + i] = pixels[si + i + 2];
          bitmap.data[di + i + 1] = pixels[si + i + 1];
          bitmap.data[di + i + 2] = red;
          bitmap.data[di + i + 3] = pixels[si + i + 3];
        }
      } else if (si + bytes <= pixels.length) {
        bitmap.data.set(pixels.subarray(si, si + bytes), di);
      } else {
        // A short `pixels` writes 0 past its end, as an out-of-range read stores undefined.
        for (let i = 0; i < bytes; i++) bitmap.data[di + i] = pixels[si + i];
      }
    }
  }
  invalidateBitmap(bitmap);
}

/**
 * Writes `pixels` into `dest`, overwriting existing content. Each entry is a
 * packed `0xRRGGBBAA` color (the form `setBitmapPixel` takes), read in
 * row-major order. `pixels` must hold at least `dest.width * dest.height`
 * entries. This is the color-per-element counterpart to `writeBitmapPixels`.
 */
export function writeBitmapPixels32(dest: Readonly<BitmapRegion>, pixels: ArrayLike<number>): void {
  const bitmapOffsets = CHANNEL_OFFSETS[dest.bitmap.format];
  const bitmap = dest.bitmap;
  const data = bitmap.data;
  const x0 = Math.max(dest.x, 0);
  const x1 = Math.min(dest.x + dest.width, bitmap.width);
  const y0 = Math.max(dest.y, 0);
  const y1 = Math.min(dest.y + dest.height, bitmap.height);
  if (x1 > x0) {
    for (let y = y0; y < y1; y++) {
      let si = (y - dest.y) * dest.width + (x0 - dest.x);
      let di = (y * bitmap.width + x0) * 4;
      for (let x = x0; x < x1; x++, si++, di += 4) {
        const color = pixels[si];
        data[di + bitmapOffsets[0]] = (color >>> 24) & 0xff;
        data[di + 1] = (color >> 16) & 0xff;
        data[di + bitmapOffsets[2]] = (color >> 8) & 0xff;
        data[di + 3] = color & 0xff;
      }
    }
  }
  invalidateBitmap(bitmap);
}

// Premultiplied-free Porter-Duff coverage factors [Fa, Fb] for a BitmapCompositeMode, applied to the
// source and backdrop contributions respectively (out = Fa·αs·Cs' + Fb·αb·Cb over αo = Fa·αs + Fb·αb). The
// color-blend modes and any unknown mode composite source-over ([1, 1−αs]); the coverage operators pick
// their own factor pair. bitmap owns this Porter-Duff kernel (it does not depend on @flighthq/effects) so
// it stays self-contained for the WASM port.
function porterDuffFactors(mode: BitmapCompositeMode, srcA: number, dstA: number): [number, number] {
  switch (mode) {
    case BitmapCompositeMode.DestinationOver:
      return [1 - dstA, 1];
    case BitmapCompositeMode.SourceIn:
      return [dstA, 0];
    case BitmapCompositeMode.DestinationIn:
      return [0, srcA];
    case BitmapCompositeMode.SourceOut:
      return [1 - dstA, 0];
    case BitmapCompositeMode.DestinationOut:
      return [0, 1 - srcA];
    case BitmapCompositeMode.SourceAtop:
      return [dstA, 1 - srcA];
    case BitmapCompositeMode.DestinationAtop:
      return [1 - dstA, srcA];
    case BitmapCompositeMode.Xor:
      return [1 - dstA, 1 - srcA];
    case BitmapCompositeMode.Copy:
      return [1, 0];
    case BitmapCompositeMode.Clear:
      return [0, 0];
    default:
      return [1, 1 - srcA];
  }
}

// Separable per-channel color blend on 0..255 values. The coverage operators, Normal, and any unlisted
// mode return the source channel unchanged, so the composite reduces to the operator's Porter-Duff combine
// with no color mixing.
function blendChannel(mode: BitmapCompositeMode, cb: number, cs: number): number {
  switch (mode) {
    case BitmapCompositeMode.Multiply:
      return (cb * cs) / 255;
    case BitmapCompositeMode.Screen:
      return cb + cs - (cb * cs) / 255;
    case BitmapCompositeMode.Add:
      return Math.min(255, cb + cs);
    case BitmapCompositeMode.Subtract:
      return Math.max(0, cb - cs);
    case BitmapCompositeMode.Darken:
      return Math.min(cb, cs);
    case BitmapCompositeMode.Lighten:
      return Math.max(cb, cs);
    case BitmapCompositeMode.Difference:
      return Math.abs(cb - cs);
    case BitmapCompositeMode.Exclusion:
      return cb + cs - (2 * cb * cs) / 255;
    case BitmapCompositeMode.Overlay:
      return cb < 128 ? (2 * cb * cs) / 255 : 255 - (2 * (255 - cb) * (255 - cs)) / 255;
    case BitmapCompositeMode.HardLight:
      return cs < 128 ? (2 * cb * cs) / 255 : 255 - (2 * (255 - cb) * (255 - cs)) / 255;
    case BitmapCompositeMode.SoftLight:
      return softLightChannel(cb, cs);
    case BitmapCompositeMode.ColorDodge:
      return cs >= 255 ? 255 : Math.min(255, (cb * 255) / (255 - cs));
    case BitmapCompositeMode.ColorBurn:
      return cs <= 0 ? 0 : 255 - Math.min(255, ((255 - cb) * 255) / cs);
    case BitmapCompositeMode.Invert:
      return 255 - cb;
    default:
      return cs;
  }
}

// W3C soft-light per channel on 0..255 (the Photoshop/CSS pegtop-free formula). `cb` = backdrop,
// `cs` = source; both 0..255. The two-branch D(cb) form used by the spec, evaluated in normalized
// 0..1 space then scaled back.
function softLightChannel(cb: number, cs: number): number {
  const b = cb / 255;
  const s = cs / 255;
  const d = b <= 0.25 ? ((16 * b - 12) * b + 4) * b : Math.sqrt(b);
  const out = s <= 0.5 ? b - (1 - 2 * s) * b * (1 - b) : b + (2 * s - 1) * (d - b);
  return out * 255;
}

function compositePixelInto(
  dest: Uint8Array,
  destOffsets: readonly number[],
  di: number,
  r: number,
  g: number,
  b: number,
  a: number,
  mode: BitmapCompositeMode,
): void {
  const srcA = a / 255;
  const dstA = dest[di + 3] / 255;
  // W3C compositing: αo = Fa·αs + Fb·αb, Co = (Fa·αs·Cs' + Fb·αb·Cb) / αo, where Cs' is the blended source
  // color and (Fa, Fb) are the mode's Porter-Duff factors. Source-over + a blend function covers the color
  // modes; the coverage operators (Erase = DestinationOut, Alpha = DestinationIn, …) fall out of the same
  // formula with a Normal blend. Read backdrop channels before writing any of them.
  const [fa, fb] = porterDuffFactors(mode, srcA, dstA);
  const outA = fa * srcA + fb * dstA;
  if (outA <= 0) {
    dest[di + destOffsets[0]] = 0;
    dest[di + 1] = 0;
    dest[di + destOffsets[2]] = 0;
    dest[di + 3] = 0;
    return;
  }
  const cbR = dest[di + destOffsets[0]];
  const cbG = dest[di + 1];
  const cbB = dest[di + destOffsets[2]];
  const csR = (1 - dstA) * r + dstA * blendChannel(mode, cbR, r);
  const csG = (1 - dstA) * g + dstA * blendChannel(mode, cbG, g);
  const csB = (1 - dstA) * b + dstA * blendChannel(mode, cbB, b);
  dest[di + destOffsets[0]] = Math.round((fa * srcA * csR + fb * dstA * cbR) / outA);
  dest[di + 1] = Math.round((fa * srcA * csG + fb * dstA * cbG) / outA);
  dest[di + destOffsets[2]] = Math.round((fa * srcA * csB + fb * dstA * cbB) / outA);
  dest[di + 3] = Math.round(outA * 255);
}
