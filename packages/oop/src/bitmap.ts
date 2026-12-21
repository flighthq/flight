import type {
  Bitmap as BitmapRaw,
  BitmapEdgeMode,
  HostBitmapEncodeCapability,
  HostBitmapReadbackCapability,
  ImageChannel,
  ImageFormat,
} from '@flighthq/bitmap/contract';
import {
  captureBitmapFromImageResource,
  cloneBitmap,
  compareBitmap,
  convertBitmapAlphaType,
  createBitmap,
  createBitmapFromImageSource,
  cropBitmap,
  encodeBitmap,
  extendBitmap,
  floodFillBitmap,
  getBitmapCoverage,
  getBitmapHeight,
  getBitmapPixel,
  getBitmapPixelChannel,
  getBitmapPixelLuminance,
  getBitmapPixelRgb,
  getBitmapWidth,
  invalidateBitmap,
  scrollBitmap,
  setBitmapPixel,
  setBitmapPixelRgb,
  shareBitmap,
  splitBitmapChannels,
  trimBitmap,
} from '@flighthq/bitmap/contract';
import type { RectangleLike } from '@flighthq/geometry/contract';
import type { ImageResource as ImageResourceRaw } from '@flighthq/image/contract';
import type { AlphaType, PixelFormat } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import type { ImageResource } from './imageResource.ts';
import type { Rectangle } from './rectangle.ts';
import { TextureSource } from './textureSource.ts';

export class Bitmap extends TextureSource {
  declare readonly raw: BitmapRaw;

  constructor(raw: BitmapRaw) {
    super(raw);
  }

  static captureFromImageResource(
    hostBitmapReadback: Readonly<HostBitmapReadbackCapability>,
    resource: ImageResource | Readonly<ImageResourceRaw>,
  ): Bitmap | null {
    const raw = captureBitmapFromImageResource(
      hostBitmapReadback,
      resource instanceof Entity ? resource.raw : resource,
    );
    return raw === null || raw === undefined ? raw : Bitmap.from(raw);
  }

  /**
   * Creates a `width` x `height` bitmap filled with `color`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`).
   * The default 0 is transparent black.
   */
  static create(width: number, height: number, color?: number): Bitmap {
    return new Bitmap(createBitmap(width, height, color));
  }

  static createFromImageSource(
    hostBitmapReadback: Readonly<HostBitmapReadbackCapability>,
    source: CanvasImageSource,
    width: number,
    height: number,
  ): Bitmap | null {
    const raw = createBitmapFromImageSource(hostBitmapReadback, source, width, height);
    return raw === null || raw === undefined ? raw : Bitmap.from(raw);
  }

  static override from(raw: BitmapRaw): Bitmap {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Bitmap ? (new Class(raw) as Bitmap) : new Bitmap(raw);
    }
    if (wrapper instanceof Bitmap) return wrapper;
    throw new TypeError('Cannot create Bitmap: the entity already has a different wrapper');
  }

  get buffer(): BitmapRaw['data']['buffer'] {
    return this.raw.data.buffer;
  }

  get byteLength(): number {
    return this.raw.data.byteLength;
  }

  get byteOffset(): number {
    return this.raw.data.byteOffset;
  }

  get BYTES_PER_ELEMENT(): number {
    return this.raw.data.BYTES_PER_ELEMENT;
  }

  get data(): Uint8Array<ArrayBuffer> {
    return this.raw.data;
  }

  get format(): PixelFormat {
    return this.raw.format;
  }

  set format(value: PixelFormat) {
    this.raw.format = value;
  }

  /** Returns the bitmap height in pixels. */
  override get height(): number {
    return getBitmapHeight(this.raw);
  }

  override get kind(): BitmapRaw['kind'] {
    return this.raw.kind;
  }

  get length(): number {
    return this.raw.data.length;
  }

  /** Returns the bitmap width in pixels. */
  override get width(): number {
    return getBitmapWidth(this.raw);
  }

  clone(): Bitmap {
    return Bitmap.from(cloneBitmap(this.raw));
  }

  /**
   * Compares two bitmaps pixel by pixel. Returns `null` if they are identical,
   * or a new Bitmap showing per-channel absolute differences (with alpha set to
   * 255 wherever any channel differs). Throws if the bitmaps have different
   * dimensions — comparing incompatible bitmaps is a programmer error.
   */
  compare(other: Bitmap | Readonly<BitmapRaw>): Bitmap | null {
    const raw = compareBitmap(this.raw, other instanceof Entity ? other.raw : other);
    return raw === null || raw === undefined ? raw : Bitmap.from(raw);
  }

  /**
   * Converts the alpha representation of `out` in place between `'straight'` and
   * `'premultiplied'`. If `out.alphaType` already matches `target`, this is a
   * no-op (neither pixel data nor the metadata field changes).
   *
   * - `'straight' → 'premultiplied'`: RGB channels are multiplied by alpha/255.
   * - `'premultiplied' → 'straight'`: RGB channels are divided by alpha/255.
   *   Pixels with alpha=0 are left as `(0,0,0,0)`.
   *
   * Updates `out.alphaType` to `target` after conversion.
   */
  convertAlphaType(target: AlphaType): this {
    convertBitmapAlphaType(this.raw, target);
    return this;
  }

  /**
   * Allocates a new `Bitmap` containing the pixels of `source` cropped to
   * `rect`. `rect` coordinates are relative to the `source` bitmap origin
   * (not to a region offset). Pixels of `rect` that fall outside the bitmap
   * are filled with transparent black.
   *
   * Returns a new `Bitmap` with the same `gamut`, `alphaType`, and
   * `format` as `source`, with dimensions equal to `rect.width × rect.height`.
   */
  crop(rect: Rectangle | Readonly<RectangleLike>): Bitmap {
    return Bitmap.from(cropBitmap(this.raw, rect instanceof Entity ? rect.raw : rect));
  }

  encode(
    hostBitmapEncode: Readonly<HostBitmapEncodeCapability>,
    format?: ImageFormat,
    quality?: number,
  ): Uint8Array | null {
    return encodeBitmap(hostBitmapEncode, this.raw, format, quality);
  }

  /**
   * Allocates a new `Bitmap` with `source` padded by `left`, `top`, `right`,
   * and `bottom` pixels on each side. Added pixels are filled according to
   * `edgeMode`:
   * - `'transparent'` (default): filled with transparent black.
   * - `'clamp'`: border pixels of `source` are repeated.
   * - `'wrap'`: `source` is tiled.
   * - `'mirror'`: `source` is mirrored at the edges.
   *
   * When `edgeMode` is `'transparent'`, the optional `fillColor` (packed RGBA,
   * e.g. `0xffffffff` for opaque white) overrides the default transparent fill.
   * It is ignored for all other edge modes.
   */
  extend(
    left: number,
    top: number,
    right: number,
    bottom: number,
    edgeMode?: BitmapEdgeMode,
    fillColor?: number,
  ): Bitmap {
    return Bitmap.from(extendBitmap(this.raw, left, top, right, bottom, edgeMode, fillColor));
  }

  /**
   * Flood-fills a connected region of `out` starting at `(x, y)` with `color`, a packed 0xRRGGBBAA
   * color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). Uses a module-level visited buffer that grows as needed and is
   * reused across calls.
   */
  floodFill(x: number, y: number, color: number): this {
    floodFillBitmap(this.raw, x, y, color);
    return this;
  }

  /**
   * Returns the fraction of pixels (0..1) that differ from `backgroundColor` by more than
   * `channelTolerance` on at least one RGBA channel. This is the "did anything render" signal: a blank
   * frame (the whole bitmap still the clear colour, or fully transparent) returns ~0; a populated
   * frame returns a meaningful fraction. `backgroundColor` is a packed 0xRRGGBBAA value (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`) — pass the
   * render state's clear colour. `channelTolerance` (0..255) absorbs antialiasing fringe around the
   * cleared edges so a genuinely empty frame does not creep above zero.
   */
  getCoverage(backgroundColor: number, channelTolerance?: number): number {
    return getBitmapCoverage(this.raw, backgroundColor, channelTolerance);
  }

  getPixel(x: number, y: number): number {
    return getBitmapPixel(this.raw, x, y);
  }

  getPixelChannel(x: number, y: number, channel: ImageChannel): number {
    return getBitmapPixelChannel(this.raw, x, y, channel);
  }

  getPixelLuminance(x: number, y: number): number {
    return getBitmapPixelLuminance(this.raw, x, y);
  }

  getPixelRgb(x: number, y: number): number {
    return getBitmapPixelRgb(this.raw, x, y);
  }

  invalidate(): void {
    invalidateBitmap(this.raw);
  }

  /**
   * Scrolls the content of `out` by `(dx, dy)`, wrapping at the edges.
   * Uses a module-level scratch buffer that grows as needed and is reused
   * across calls.
   */
  scroll(dx: number, dy: number): this {
    scrollBitmap(this.raw, dx, dy);
    return this;
  }

  /** Writes `color`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`), to pixel (`x`, `y`). */
  setPixel(x: number, y: number, color: number): this {
    setBitmapPixel(this.raw, x, y, color);
    return this;
  }

  /**
   * Writes the red, green and blue of `color`, a 24-bit 0xRRGGBB value, to pixel (`x`, `y`), keeping the
   * pixel's alpha. `getColorRgb` from `@flighthq/color` takes the 0xRRGGBB part of a packed 0xRRGGBBAA color.
   */
  setPixelRgb(x: number, y: number, color: number): this {
    setBitmapPixelRgb(this.raw, x, y, color);
    return this;
  }

  share(): Bitmap {
    return Bitmap.from(shareBitmap(this.raw));
  }

  /**
   * Splits `source` into four single-channel grayscale bitmaps (R, G, B, A).
   * Each output bitmap is the same dimensions as `source`; each pixel's value
   * is taken from the corresponding channel of the source pixel and written to
   * the R, G, B, and A channels of the output (i.e. a red value of 0xAA produces
   * 0xAAAAAAAA in the R bitmap).
   *
   * Returns an array of four bitmaps in RGBA order: `[r, g, b, a]`.
   */
  splitChannels(): [BitmapRaw, BitmapRaw, BitmapRaw, BitmapRaw] {
    return splitBitmapChannels(this.raw);
  }

  /**
   * Allocates a new `Bitmap` with the transparent border of `source` removed.
   * Finds the tightest bounding box of all pixels with alpha > 0 and returns a
   * new bitmap cropped to that box. If the entire bitmap is transparent,
   * returns a 1×1 transparent bitmap.
   */
  trim(): Bitmap {
    return Bitmap.from(trimBitmap(this.raw));
  }
}
