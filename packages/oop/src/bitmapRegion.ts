import type { ColorScaleBiasLike } from '@flighthq/adjustments/contract';
import type {
  Bitmap as BitmapRaw,
  BitmapBevelOptions,
  BitmapBoxBlurOptions,
  BitmapCompositeMode,
  BitmapConvolutionOptions,
  BitmapDisplacementMapOptions,
  BitmapDropShadowOptions,
  BitmapEdgeMode,
  BitmapGlowOptions,
  BitmapGradientBevelOptions,
  BitmapGradientGlowOptions,
  BitmapInnerGlowOptions,
  BitmapInnerShadowOptions,
  BitmapRegion as BitmapRegionRaw,
  BitmapResizeMode,
  BitmapSharpenOptions,
  GradientSpread,
  ImageChannel,
  ThresholdOperation,
} from '@flighthq/bitmap/contract';
import {
  applyBitmapColorScaleBias,
  applyBitmapCurve,
  applyBitmapLevels,
  applyBitmapPaletteMap,
  applyBitmapThreshold,
  bevelBitmap,
  boxBlurBitmap,
  colorMatrixBitmap,
  combineBitmapAlphaMask,
  compositeBitmapPixels,
  compositeBitmapRegion,
  compositePremultipliedBitmapRegion,
  convolveBitmap,
  copyBitmapAlpha,
  copyBitmapChannel,
  copyBitmapPixels,
  copyBitmapRegionWithAlpha,
  createBitmapRegion,
  dilateBitmap,
  displaceBitmap,
  dissolveBitmapPixels,
  dropShadowBitmap,
  equalizeBitmapHistogram,
  erodeBitmap,
  extractBitmapPixels,
  extractBitmapPixels32,
  fillBitmapLinearGradient,
  fillBitmapNoise,
  fillBitmapPerlinNoise,
  fillBitmapRadialGradient,
  fillBitmapRectangle,
  fillBitmapTurbulence,
  flipBitmapHorizontal,
  flipBitmapVertical,
  gaussianBlurBitmap,
  getBitmapColorBoundsRectangle,
  glowBitmap,
  gradientBevelBitmap,
  gradientGlowBitmap,
  innerGlowBitmap,
  innerShadowBitmap,
  medianBitmap,
  mergeBitmap,
  mergeBitmapChannels,
  multiplyBitmapAlpha,
  pixelateBitmap,
  resizeBitmap,
  rotateBitmap,
  rotateBitmapClockwise,
  rotateBitmapCounterClockwise,
  setBitmapAlpha,
  setBitmapRegion,
  sharpenBitmap,
  transformBitmap,
  warpBitmap,
  warpBitmapQuad,
  writeBitmapPixels,
  writeBitmapPixels32,
} from '@flighthq/bitmap/contract';
import type { RectangleLike } from '@flighthq/geometry/contract';
import type { AlphaType } from '@flighthq/texture/contract';

import { Bitmap } from './bitmap.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class BitmapRegion extends Entity {
  declare readonly raw: BitmapRegionRaw;

  constructor(raw: BitmapRegionRaw) {
    super(raw);
  }

  /**
   * Allocates a `BitmapRegion`. With no bounds it covers the whole bitmap, so
   * `createBitmapRegion(bitmap)` is the fast path for "operate on everything".
   *
   * Region functions read these fields synchronously and never retain the object,
   * so in a hot loop you can allocate one region up front and reuse it with
   * `setBitmapRegion` instead of building a literal per call.
   */
  static create(bitmap: Bitmap | BitmapRaw, x?: number, y?: number, width?: number, height?: number): BitmapRegion {
    return new BitmapRegion(createBitmapRegion(bitmap instanceof Entity ? bitmap.raw : bitmap, x, y, width, height));
  }

  static override from(raw: BitmapRegionRaw): BitmapRegion {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BitmapRegion(raw);
    if (wrapper instanceof BitmapRegion) return wrapper;
    throw new TypeError('Cannot create BitmapRegion: the entity already has a different wrapper');
  }

  get bitmap(): Bitmap {
    const raw = this.raw.bitmap;
    return Bitmap.from(raw);
  }

  set bitmap(value: Bitmap | BitmapRaw) {
    this.raw.bitmap = value instanceof Entity ? value.raw : value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  /**
   * Applies normalized-linear color scale/bias to `source`, writing into `dest`. The transformed
   * size is the overlap of the two regions; pixels outside either bitmap are
   * skipped. Safe to pass the same bitmap and region in `dest` and `source` for
   * in-place modification (each pixel is read before it is written).
   */
  applyColorScaleBias(source: BitmapRegion | Readonly<BitmapRegionRaw>, ct: Readonly<ColorScaleBiasLike>): void {
    applyBitmapColorScaleBias(this.raw, source instanceof Entity ? source.raw : source, ct);
  }

  /**
   * Applies a 256-entry per-channel lookup table (LUT) to `out`. The LUT maps
   * each channel's input value (0–255) to an output value (0–255). To apply
   * a single curve to all RGB channels, pass the same array for R, G, and B.
   * To leave a channel unchanged, pass `null`; that channel is copied unchanged.
   *
   * All non-null LUT arrays must have exactly 256 entries. The alpha channel
   * is never remapped unless `alpha` is provided.
   *
   * `out` and `source` may alias the same region — each pixel is read before
   * it is written.
   */
  applyCurve(
    redLut: ArrayLike<number> | null,
    greenLut: ArrayLike<number> | null,
    blueLut: ArrayLike<number> | null,
    alphaLut?: ArrayLike<number> | null,
    out: BitmapRegion = this,
  ): BitmapRegion {
    applyBitmapCurve(out.raw, this.raw, redLut, greenLut, blueLut, alphaLut);
    return out;
  }

  /**
   * Applies a levels adjustment to `out`, stretching pixel values from the input
   * range `[blackPoint, whitePoint]` to the full 0–255 output range, with a
   * mid-tone `gamma` correction applied before the output stretch.
   *
   * - `blackPoint` (default 0): input value that maps to 0 (blacks point).
   * - `whitePoint` (default 255): input value that maps to 255 (whites point).
   * - `gamma` (default 1): exponent for the midtone curve. Values < 1 lighten
   *   midtones; values > 1 darken them.
   *
   * Alpha channel is passed through unchanged. `out` and `source` may alias.
   */
  applyLevels(blackPoint?: number, whitePoint?: number, gamma?: number, out: BitmapRegion = this): BitmapRegion {
    applyBitmapLevels(out.raw, this.raw, blackPoint, whitePoint, gamma);
    return out;
  }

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
  applyPaletteMap(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    redMap: ArrayLike<number> | null,
    greenMap: ArrayLike<number> | null,
    blueMap: ArrayLike<number> | null,
    alphaMap: ArrayLike<number> | null,
  ): void {
    applyBitmapPaletteMap(
      this.raw,
      source instanceof Entity ? source.raw : source,
      redMap,
      greenMap,
      blueMap,
      alphaMap,
    );
  }

  /**
   * Tests each pixel of `source` and writes `color` (packed 0xRRGGBBAA; build one with `packColor` or `packOpaqueColor` from `@flighthq/color`)
   * into `dest` where the test passes, or optionally copies the source pixel where it fails. The tested size
   * is the overlap of the two regions. Returns the number of pixels that passed.
   *
   * The comparison is performed on the full packed 0xRRGGBBAA pixel value under
   * `mask`. To test a single channel, supply a mask that isolates it — for
   * example 0x000000ff tests only the alpha byte, and 0xff000000 tests only red.
   *
   * Safe to pass the same bitmap and region in `dest` and `source` (each pixel
   * is read before it is written).
   */
  applyThreshold(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    operation: ThresholdOperation,
    thresholdValue: number,
    color?: number,
    mask?: number,
    copySource?: boolean,
  ): number {
    return applyBitmapThreshold(
      this.raw,
      source instanceof Entity ? source.raw : source,
      operation,
      thresholdValue,
      color,
      mask,
      copySource,
    );
  }

  /**
   * Produces a bevel mask in `out`: a tinted highlight on the edge facing the
   * light and a shadow on the opposite edge, derived from the directional
   * gradient of the source's blurred alpha.
   *
   * The edge gradient is `m(p - L) - m(p + L)` where `m` is the blurred alpha and
   * `L = (cos(angle), sin(angle)) * distance`. A positive gradient (edge facing the
   * light) draws the highlight color; a negative gradient draws the shadow color.
   *
   * `type` clips the result: 'inner' keeps it inside the shape, 'outer' outside,
   * 'both' applies no clipping.
   *
   * To complete the effect, composite `out` over the original source.
   *
   * `scratch` must be at least `source.width * source.height * 4` bytes; it must
   * be a distinct buffer from `out` (the blurred alpha is sampled while `out` is
   * written). Its contents are undefined after the call.
   *
   * `out` must NOT alias `source.bitmap.data`: `out` is used as the blur scratch,
   * and the source alpha is read again afterward for `inner`/`outer` clipping.
   */
  bevel(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapBevelOptions>): void {
    bevelBitmap(out, scratch, this.raw, options);
  }

  /**
   * Applies a box blur to `source` and writes the result into `out`.
   * `scratch` is a ping-pong buffer; its contents are undefined after the
   * call. Both must be at least `source.width * source.height * 4` bytes.
   *
   * `radiusX` and `radiusY` are the blur radius in pixels (default 2). `passes`
   * repeats the H+V pass pair (default 1); multiple passes approximate a Gaussian.
   *
   * Safe to pass `source.bitmap.data` as `out` when the region covers the
   * full bitmap.
   */
  boxBlur(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapBoxBlurOptions>): void {
    boxBlurBitmap(out, scratch, this.raw, options);
  }

  /**
   * Applies a 4×5 color matrix to `source` and writes into `out`.
   * `out` must be at least `source.width * source.height * 4` bytes.
   *
   * Safe to pass `source.bitmap.data` as `out` when the region covers the
   * full bitmap — each pixel's input channels are read before any channel
   * of that pixel is written.
   */
  colorMatrix(matrix: ArrayLike<number>, out: Uint8Array): void {
    colorMatrixBitmap(out, this.raw, matrix);
  }

  /**
   * Copies straight RGB from source and multiplies its alpha by mask alpha, rounded
   * to the nearest byte. All three rectangles align at their top-left corners.
   * Either input can overlap the destination.
   */
  combineAlphaMask(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    mask: BitmapRegion | Readonly<BitmapRegionRaw>,
  ): void {
    combineBitmapAlphaMask(
      this.raw,
      source instanceof Entity ? source.raw : source,
      mask instanceof Entity ? mask.raw : mask,
    );
  }

  /**
   * Alpha-composites `source` over `dest`. See `compositeBitmapPixels` for the
   * `mode` semantics.
   */
  composite(source: BitmapRegion | Readonly<BitmapRegionRaw>, mode?: BitmapCompositeMode): void {
    compositeBitmapRegion(this.raw, source instanceof Entity ? source.raw : source, mode);
  }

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
  compositePixels(pixels: Readonly<Uint8Array>, mode?: BitmapCompositeMode): void {
    compositeBitmapPixels(this.raw, pixels, mode);
  }

  /** Source-over for premultiplied regions. An opaque destination ignores stored alpha and writes 255. */
  compositePremultiplied(source: BitmapRegion | Readonly<BitmapRegionRaw>, opaqueDestination: boolean): void {
    compositePremultipliedBitmapRegion(this.raw, source instanceof Entity ? source.raw : source, opaqueDestination);
  }

  /**
   * Applies a convolution kernel to `source` and writes into `out`.
   * `out` must be at least `source.width * source.height * 4` bytes.
   *
   * `out` must not alias `source.bitmap.data` — convolution reads neighboring
   * pixels during kernel evaluation; overlapping source and destination produces
   * undefined results.
   *
   * Edge modes:
   *   - `'clamp'` (default): repeat the nearest edge pixel
   *   - `'transparent'`: treat out-of-bounds samples as transparent black
   *   - `'wrap'`: tile the bitmap toroidally
   *   - `'mirror'`: reflect the image at boundaries
   */
  convolve(options: Readonly<BitmapConvolutionOptions>, out: Uint8Array): void {
    convolveBitmap(out, this.raw, options);
  }

  /**
   * Copies only the alpha channel from the `source` region into the `dest`
   * region. RGB channels of `dest` are left unchanged. The copied size is the
   * overlap of the two regions.
   *
   * Safe to pass the same bitmap and region in `dest` and `source` (no-op on
   * alpha since each value is read and immediately written to the same location).
   */
  copyAlpha(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    copyBitmapAlpha(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Copies one channel of `source` into a channel of `dest`. The copied size is
   * the overlap of the two regions; pixels outside either bitmap are skipped.
   *
   * Safe to pass the same bitmap in `dest` and `source` as long as `destChannel`
   * and `sourceChannel` differ (each pixel writes a different byte than it reads).
   * Copying a channel to itself is always a no-op regardless of aliasing.
   */
  copyChannel(
    destChannel: ImageChannel,
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    sourceChannel: ImageChannel,
  ): void {
    copyBitmapChannel(this.raw, destChannel, source instanceof Entity ? source.raw : source, sourceChannel);
  }

  /**
   * Copies `source` into `dest`. The copied size is the overlap of the two
   * regions; pixels outside either bitmap are skipped. When `composite` is
   * true, `source` is alpha-composited (Porter-Duff source-over) over `dest`
   * instead of overwriting it.
   *
   * Safe to pass the same bitmap in `dest` and `source` when the regions do not
   * overlap. Overlapping regions produce undefined results because pixels are
   * written before all source reads are complete.
   */
  copyPixels(source: BitmapRegion | Readonly<BitmapRegionRaw>, composite?: boolean): void {
    copyBitmapPixels(this.raw, source instanceof Entity ? source.raw : source, composite);
  }

  /**
   * Copies the common area. 'premultiplied' multiplies straight RGB by alpha, 'straight'
   * unpremultiplies, and 'opaque' preserves RGB and forces alpha to 255. The caller selects
   * the conversion independently of whole-bitmap metadata, which is unchanged.
   * Overlapping regions read the original pixels.
   */
  copyWithAlpha(source: BitmapRegion | Readonly<BitmapRegionRaw>, target: AlphaType): void {
    copyBitmapRegionWithAlpha(this.raw, source instanceof Entity ? source.raw : source, target);
  }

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
  dilate(radius: number, out: Uint8Array): void {
    dilateBitmap(out, this.raw, radius);
  }

  /**
   * Warps `source` by sampling each output pixel from a displaced source position,
   * writing into `out`. The displacement for pixel (px, py) is read from `map` at
   * the aligned position and scaled:
   *
   *   dx = (mapValueX / 255 - 0.5) * scaleX
   *   dy = (mapValueY / 255 - 0.5) * scaleY
   *
   * A map value of 128 is approximately neutral (< 0.2px shift). Sampling uses
   * bilinear interpolation.
   *
   * When `edgeMode` is set, it controls out-of-bounds behaviour using the standard
   * `BitmapEdgeMode` values (`'clamp'`, `'wrap'`, `'mirror'`, `'transparent'`).
   * Otherwise `mode` is used: `'wrap'` tiles, `'clamp'` holds the edge, `'ignore'`
   * keeps the undisplaced source pixel, and `'color'` fills with `fillColor`.
   *
   * `out` must be at least `source.width * source.height * 4` bytes and must NOT
   * alias `source.bitmap.data` — output pixels read arbitrary source positions.
   */
  displace(options: Readonly<BitmapDisplacementMapOptions>, out: Uint8Array): void {
    displaceBitmap(out, this.raw, options);
  }

  /**
   * Transitions `dest` toward `source` one batch of pixels at a time, in a
   * deterministic pseudo-random order — the classic dissolve wipe. Each call
   * dissolves up to `pixelCount` not-yet-dissolved pixels and returns the next
   * seed; pass that value back on the following call to continue the wipe without
   * revisiting any pixel. Start a fresh dissolve with `seed = 0`. Once every pixel
   * has dissolved the returned seed is terminal: further calls with it are no-ops.
   *
   * `seed` is an opaque progress cursor over a fixed permutation of the region's
   * pixels, not a color or coordinate. The dissolve order is fully deterministic
   * in the region's dimensions.
   *
   * When `source` is the same region as `dest` (same bitmap and identical
   * bounds), dissolved pixels are set to `fillColor` (packed `0xRRGGBBAA`; build one with `packColor` or `packOpaqueColor` from `@flighthq/color`);
   * otherwise each is copied from the matching pixel in
   * `source` and `fillColor` is ignored. Pixels that fall outside the bitmap are
   * clipped but still consume a step of the sequence.
   */
  dissolvePixels(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    seed: number,
    pixelCount: number,
    fillColor?: number,
  ): number {
    return dissolveBitmapPixels(this.raw, source instanceof Entity ? source.raw : source, seed, pixelCount, fillColor);
  }

  /**
   * Produces the blurred shadow mask for a drop shadow effect, writing into
   * `out`. The result is a tinted, blurred alpha mask derived from `source`.
   *
   * To complete the effect, composite `out` onto the destination at the shadow
   * offset, then apply source compositing:
   *
   *   compositeBitmapPixels(destRegion, out);   // shadow at (dx+offsetX, dy+offsetY)
   *   compositeBitmapRegion(destRegion, source); // sourceMode 'draw'
   *   // sourceMode 'hide': omit source; sourceMode 'knockout': destination-out source alpha.
   *
   * `scratch` must be at least `source.width * source.height * 4` bytes.
   * Its contents are undefined after the call.
   *
   * Safe to pass `source.bitmap.data` as `out` when the region covers the
   * full bitmap.
   */
  dropShadow(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapDropShadowOptions>): void {
    dropShadowBitmap(out, scratch, this.raw, options);
  }

  /**
   * Applies histogram equalization to `source`, writing into `dest`. Each RGB
   * channel is equalized independently using its cumulative distribution function,
   * spreading the tonal range across the full 0..255 output. The alpha channel is
   * copied unchanged.
   *
   * Safe to pass the same bitmap and region in `dest` and `source` for in-place
   * equalization (the palette map reads each pixel before writing it).
   */
  equalizeHistogram(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    equalizeBitmapHistogram(this.raw, source instanceof Entity ? source.raw : source);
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
  erode(radius: number, out: Uint8Array): void {
    erodeBitmap(out, this.raw, radius);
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
  extractPixels(out: Uint8Array): void {
    extractBitmapPixels(out, this.raw);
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
  extractPixels32(out: Uint32Array): void {
    extractBitmapPixels32(out, this.raw);
  }

  /**
   * Fills the `dest` region with a linear gradient defined by two points `(x0, y0)`
   * and `(x1, y1)` in region-local coordinates. Each pixel's position along the
   * gradient axis maps to a ramp index (0–255), which is looked up in the 256-entry
   * RGBA `ramp` (1024 bytes). Build the ramp with `buildBitmapGradientRamp`.
   *
   * `spread` controls what happens outside the axis span:
   * - `'pad'` (default): extends the first or last stop color.
   * - `'repeat'`: tiles the gradient.
   * - `'reflect'`: mirrors the gradient alternately.
   *
   * Pixels outside the bitmap bounds are skipped.
   */
  fillLinearGradient(
    ramp: Readonly<Uint8Array>,
    x0: number,
    y0: number,
    x1: number,
    y1: number,
    spread?: GradientSpread,
  ): void {
    fillBitmapLinearGradient(this.raw, ramp, x0, y0, x1, y1, spread);
  }

  /**
   * Fills the `dest` region with uniform random noise in `[low, high]`, derived
   * deterministically from `seed` (the same seed always produces the same image,
   * which a `Math.random()` fill could not guarantee — important for reproducible
   * tests and a future C port). Region pixels outside the bitmap are skipped.
   *
   * When `grayScale` is true, R, G, and B share one value per pixel; otherwise
   * each channel is independent. Alpha is set fully opaque (255).
   */
  fillNoise(seed: number, low?: number, high?: number, grayScale?: boolean): void {
    fillBitmapNoise(this.raw, seed, low, high, grayScale);
  }

  /**
   * Fills `out` with fractal value noise summed over `octaves`. `baseX` and
   * `baseY` are the wavelengths (in pixels) of the first octave: larger values
   * produce smoother, lower-frequency noise. Each successive octave doubles the
   * frequency and halves the amplitude. Output is normalized to 0..255.
   *
   * - `baseX`, `baseY`: wavelengths in pixels of the first octave (larger = smoother).
   * - `octaves`: number of frequency doublings (1 = smooth; higher = more detail).
   * - `seed`: deterministic integer seed.
   * - `stitch`: when `true`, the noise field tiles seamlessly at the region borders.
   * - `grayScale`: when `true`, R=G=B share one noise channel. Overrides
   *   `channelOptions` for the RGB channels.
   * - `channelOptions`: bitmask of channels to fill (default `0x7` = RGB, matching
   *   OpenFL's `perlinNoise` default). Channels not selected are left unchanged in
   *   `dest`, except alpha: when the A bit is not selected, alpha is set opaque
   *   (255) rather than left as-is. Use `BITMAP_NOISE_CHANNEL_*` constants. When
   *   `grayScale` is true the same field drives all selected RGB channels.
   *
   * Output range is normalized to 0..255. Alpha defaults to 255 unless the A
   * bit is explicitly included in `channelOptions`.
   */
  fillPerlinNoise(
    baseX: number,
    baseY: number,
    octaves: number,
    seed: number,
    grayScale?: boolean,
    stitch?: boolean,
    channelOptions?: number,
  ): void {
    fillBitmapPerlinNoise(this.raw, baseX, baseY, octaves, seed, grayScale, stitch, channelOptions);
  }

  /**
   * Fills the `dest` region with a radial gradient centered at `(cx, cy)` in
   * region-local coordinates with the given `radius`. An optional focal point
   * `(focalX, focalY)` shifts the gradient origin (defaults to the center).
   * Each pixel's normalized distance maps to a ramp index (0–255), looked up in
   * the 256-entry RGBA `ramp` (1024 bytes). Build the ramp with
   * `buildBitmapGradientRamp`.
   *
   * `spread` controls what happens outside the radius:
   * - `'pad'` (default): extends the last stop color.
   * - `'repeat'`: tiles the gradient.
   * - `'reflect'`: mirrors the gradient alternately.
   *
   * Pixels outside the bitmap bounds are skipped.
   */
  fillRadialGradient(
    ramp: Readonly<Uint8Array>,
    cx: number,
    cy: number,
    radius: number,
    focalX?: number,
    focalY?: number,
    spread?: GradientSpread,
  ): void {
    fillBitmapRadialGradient(this.raw, ramp, cx, cy, radius, focalX, focalY, spread);
  }

  /**
   * Fills the rectangular `dest` region with `color`, a packed 0xRRGGBBAA color
   * (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). Pixels of the region that fall outside the bitmap are skipped.
   */
  fillRectangle(color: number): void {
    fillBitmapRectangle(this.raw, color);
  }

  /**
   * Fills `dest` with fractal **turbulence** (absolute-value fBm) value noise,
   * matching OpenFL's `BitmapData.perlinNoise` with `fractalNoise: false`.
   * Turbulence sums `abs(octave)` values, producing a more vigorous, ridge-like
   * texture than the smooth fractal sum.
   *
   * Parameters are identical to `fillBitmapPerlinNoise` except there is no
   * `fractalNoise` flag (this function _is_ the turbulence variant).
   */
  fillTurbulence(
    baseX: number,
    baseY: number,
    octaves: number,
    seed: number,
    grayScale?: boolean,
    stitch?: boolean,
    channelOptions?: number,
  ): void {
    fillBitmapTurbulence(this.raw, baseX, baseY, octaves, seed, grayScale, stitch, channelOptions);
  }

  /**
   * Mirrors the `source` region left-to-right into the `dest` region. The mirror
   * size is the overlap of the two regions. Safe to pass the same bitmap and
   * region in `dest` and `source` for an in-place flip — when aliased, columns
   * are swapped in pairs; otherwise `dest` and `source` must not overlap.
   */
  flipHorizontal(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    flipBitmapHorizontal(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Mirrors the `source` region top-to-bottom into the `dest` region. The mirror
   * size is the overlap of the two regions. Safe to pass the same bitmap and
   * region in `dest` and `source` for an in-place flip — when aliased, rows are
   * swapped in pairs; otherwise `dest` and `source` must not overlap.
   */
  flipVertical(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    flipBitmapVertical(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Applies a Gaussian blur to `source` and writes the result into `out`.
   * `scratch` is a ping-pong buffer; its contents are undefined after the
   * call. Both must be at least `source.width * source.height * 4` bytes.
   *
   * `sigmaX` and `sigmaY` are the standard deviation of the Gaussian (CSS
   * `blur(Xpx)` uses sigma = X). `sigmaY` defaults to `sigmaX`. `passes`
   * repeats the H+V pass pair (default 1).
   *
   * Safe to pass `source.bitmap.data` as `out` when the region covers the
   * full bitmap.
   */
  gaussianBlur(scratch: Uint8Array, sigmaX: number, out: Uint8Array, sigmaY?: number, passes?: number): void {
    gaussianBlurBitmap(out, scratch, this.raw, sigmaX, sigmaY, passes);
  }

  /**
   * Scans the `source` region for pixels matching `color` under `mask`
   * (`findColor` true) or not matching it (false), and returns the tightest
   * bounding rectangle of those pixels in bitmap-absolute coordinates, or `null`
   * if none match. Region pixels outside the bitmap are skipped.
   *
   * The comparison is performed on the full packed 0xRRGGBBAA pixel value (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). To
   * match by a subset of channels, supply a `mask` that isolates the relevant
   * bytes — e.g. 0xffffff00 to ignore alpha.
   */
  getColorBoundsRectangle(mask: number, color: number, findColor?: boolean): RectangleLike | null {
    return getBitmapColorBoundsRectangle(this.raw, mask, color, findColor);
  }

  /**
   * Produces the blurred glow mask for a glow effect, writing into `out`.
   * The result is a tinted, blurred alpha mask derived from `source`.
   *
   * To complete the effect, composite `out` onto the destination, then
   * apply source compositing:
   *
   *   compositeBitmapPixels(destRegion, out);   // glow
   *   compositeBitmapRegion(destRegion, source); // sourceMode 'draw'
   *   // sourceMode 'hide': omit source; sourceMode 'knockout': destination-out source alpha.
   *
   * `scratch` must be at least `source.width * source.height * 4` bytes.
   * Its contents are undefined after the call.
   *
   * Safe to pass `source.bitmap.data` as `out` when the region covers the
   * full bitmap.
   */
  glow(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapGlowOptions>): void {
    glowBitmap(out, scratch, this.raw, options);
  }

  /**
   * Produces a gradient bevel mask in `out`. Like `bevelBitmap`, but the signed
   * edge gradient (-1..1) indexes the 256-entry `ramp` instead of selecting one of
   * two flat colors: -1 maps to ramp index 0 (shadow side), 0 to 128 (flat,
   * typically transparent), +1 to 255 (highlight side).
   *
   * `ramp` must be 256 RGBA entries (1024 bytes); build it with
   * `buildBitmapGradientRamp`. `scratch` must be a distinct buffer from `out`,
   * at least `source.width * source.height * 4` bytes; its contents are undefined
   * after the call.
   *
   * `out` must NOT alias `source.bitmap.data`: `out` is used as the blur scratch,
   * and the source alpha is read again afterward for `inner`/`outer` clipping.
   */
  gradientBevel(
    scratch: Uint8Array,
    ramp: Readonly<Uint8Array>,
    out: Uint8Array,
    options?: Readonly<BitmapGradientBevelOptions>,
  ): void {
    gradientBevelBitmap(out, scratch, this.raw, ramp, options);
  }

  /**
   * Produces a gradient glow mask in `out`. Like `glowBitmap`, but the blurred
   * source alpha (0..255) indexes the 256-entry `ramp` for both color and opacity,
   * so the glow color varies with distance from the shape.
   *
   * `ramp` must be 256 RGBA entries (1024 bytes); build it with
   * `buildBitmapGradientRamp`. `scratch` must be at least
   * `source.width * source.height * 4` bytes; its contents are undefined after the
   * call. Safe to pass `source.bitmap.data` as `out` for a full-bitmap region.
   */
  gradientGlow(
    scratch: Uint8Array,
    ramp: Readonly<Uint8Array>,
    out: Uint8Array,
    options?: Readonly<BitmapGradientGlowOptions>,
  ): void {
    gradientGlowBitmap(out, scratch, this.raw, ramp, options);
  }

  /**
   * Produces the inner glow mask for a glow that hugs the inside of the source's
   * alpha boundary, writing into `out`. The inverted source alpha is blurred so
   * that the "outside" bleeds inward, then clipped by the original source alpha so
   * the effect stays within the shape, then tinted.
   *
   * To complete the effect, composite `out` over the original source:
   *
   *   compositeBitmapRegion(destRegion, source);
   *   compositeBitmapPixels(destRegion, out);   // glow on top, inside the shape
   *
   * `scratch` must be at least `source.width * source.height * 4` bytes; its
   * contents are undefined after the call.
   *
   * `out` must NOT alias `source.bitmap.data`: the original source alpha is read
   * again after blurring, so overwriting the source destroys the clip mask.
   */
  innerGlow(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapInnerGlowOptions>): void {
    innerGlowBitmap(out, scratch, this.raw, options);
  }

  /**
   * Produces the inner shadow mask for a shadow that hugs the inside of the
   * source's alpha boundary, writing into `out`. Like `innerGlowBitmap` but with
   * an opaque-black default color and a directional `offsetX`/`offsetY`: the
   * inverted-alpha field is sampled shifted by the offset before blurring, so the
   * shadow gathers toward one edge instead of ringing the boundary evenly.
   *
   * To complete the effect, composite `out` over the original source.
   *
   * `scratch` must be at least `source.width * source.height * 4` bytes; its
   * contents are undefined after the call.
   *
   * `out` must NOT alias `source.bitmap.data` — the original source alpha is read
   * again after blurring to clip the result.
   */
  innerShadow(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapInnerShadowOptions>): void {
    innerShadowBitmap(out, scratch, this.raw, options);
  }

  /**
   * Applies a median filter to `source`, writing into `out`. Each output channel
   * is the median of that channel over the `(2 * radius + 1)²` neighborhood,
   * clamped at the bitmap edges. Median filtering removes salt-and-pepper noise
   * and despeckles while preserving edges — something a linear convolution blur
   * cannot do.
   *
   * `out` must be at least `source.width * source.height * 4` bytes and must NOT
   * alias `source.bitmap.data` — each output pixel reads a neighborhood of
   * source pixels.
   */
  median(radius: number, out: Uint8Array): void {
    medianBitmap(out, this.raw, radius);
  }

  /**
   * Blends each channel of `source` into `dest` using per-channel multipliers in
   * [0, 1]: 0 keeps `dest`, 1 replaces with `source`, intermediate values blend
   * proportionally. The blended size is the overlap of the two regions; pixels
   * outside either bitmap are skipped.
   *
   * `dest` and `source` must not reference the same bitmap when their regions
   * overlap at different offsets — the blend reads both, so a write to `dest`
   * corrupts later reads from `source`. The same region in both is safe (the
   * result equals `dest` for every multiplier).
   */
  merge(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    redScale: number,
    greenScale: number,
    blueScale: number,
    alphaScale: number,
  ): void {
    mergeBitmap(this.raw, source instanceof Entity ? source.raw : source, redScale, greenScale, blueScale, alphaScale);
  }

  /**
   * Merges four single-channel bitmaps (or any full-RGBA bitmaps) into `out`
   * by taking one channel from each input bitmap:
   * - `out.R` ← `r.R` (red channel of the red-source bitmap)
   * - `out.G` ← `g.G`
   * - `out.B` ← `b.B`
   * - `out.A` ← `a.A`
   *
   * All inputs and `out` must have the same dimensions. The copied size is the
   * minimum overlap of all five bitmaps. Pixels outside any bitmap are skipped.
   */
  mergeChannels(
    g: BitmapRegion | Readonly<BitmapRegionRaw>,
    b: BitmapRegion | Readonly<BitmapRegionRaw>,
    a: BitmapRegion | Readonly<BitmapRegionRaw>,
    out: BitmapRegion = this,
  ): BitmapRegion {
    mergeBitmapChannels(
      out.raw,
      this.raw,
      g instanceof Entity ? g.raw : g,
      b instanceof Entity ? b.raw : b,
      a instanceof Entity ? a.raw : a,
    );
    return out;
  }

  /**
   * Scales every alpha value in the `out` region by `factor` (0–1). RGB channels
   * are unchanged. A `factor` of 0 makes the region fully transparent; a `factor`
   * of 1 leaves it unchanged; values in between fade it proportionally.
   *
   * `factor` is clamped to [0, 1].
   */
  multiplyAlpha(factor: number): this {
    multiplyBitmapAlpha(this.raw, factor);
    return this;
  }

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
  pixelate(blockSize: number, out: Uint8Array): void {
    pixelateBitmap(out, this.raw, blockSize);
  }

  /**
   * Resamples the `source` region into the `dest` region; `dest`'s dimensions
   * define the target size. Modes:
   *   - `'nearest'`: fast, preserves hard edges (pixel art)
   *   - `'bilinear'` (default): smooth, interpolates four surrounding pixels
   *   - `'bicubic'`: high quality, Catmull-Rom interpolation over 4×4 neighbourhood
   *
   * `edgeMode` controls how boundary interpolation handles out-of-bounds
   * coordinates.
   *
   * Set `premultiplied` to true to avoid dark-halo bleed at transparent edges.
   *
   * `dest` must not alias `source` — output pixels read arbitrary source positions.
   */
  resize(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    mode: BitmapResizeMode,
    edgeMode: BitmapEdgeMode,
    premultiplied: boolean,
  ): void {
    resizeBitmap(this.raw, source instanceof Entity ? source.raw : source, mode, edgeMode, premultiplied);
  }

  /**
   * Rotates the `source` region by `angle` radians into the `dest` region, around
   * a pivot point in source coordinates. `pivotX` and `pivotY` default to the
   * source region centre. `edgeMode` controls out-of-bounds source positions
   * (default `'clamp'`). `sampleMode` controls interpolation quality (default
   * `'bilinear'`).
   *
   * `dest` must not alias `source`.
   */
  rotate(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    angle: number,
    pivotX?: number,
    pivotY?: number,
    edgeMode?: BitmapEdgeMode,
    sampleMode?: BitmapResizeMode,
  ): void {
    rotateBitmap(this.raw, source instanceof Entity ? source.raw : source, angle, pivotX, pivotY, edgeMode, sampleMode);
  }

  /**
   * Rotates the `source` region 90° clockwise into the `dest` region. `dest`'s
   * dimensions must be swapped relative to `source` (`dest.width === source.height`,
   * `dest.height === source.width`). `dest` must not alias `source`.
   */
  rotateClockwise(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    rotateBitmapClockwise(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Rotates the `source` region 90° counter-clockwise into the `dest` region.
   * `dest`'s dimensions must be swapped relative to `source`
   * (`dest.width === source.height`, `dest.height === source.width`). `dest` must
   * not alias `source`.
   */
  rotateCounterClockwise(source: BitmapRegion | Readonly<BitmapRegionRaw>): void {
    rotateBitmapCounterClockwise(this.raw, source instanceof Entity ? source.raw : source);
  }

  /**
   * Writes region fields into an existing `out` region without allocating, and
   * returns `out`. With no bounds it covers the whole bitmap. Use this to thread
   * a single reusable region through a hot loop:
   *
   *   const r = createBitmapRegion(bitmap);
   *   for (…) fillBitmapRectangle(setBitmapRegion(r, bitmap, x, y, w, h), color);
   */
  set(bitmap: Bitmap | BitmapRaw, x?: number, y?: number, width?: number, height?: number): this {
    setBitmapRegion(this.raw, bitmap instanceof Entity ? bitmap.raw : bitmap, x, y, width, height);
    return this;
  }

  /**
   * Writes a constant `alpha` value (0–255) to every pixel in the `out` region.
   * RGB channels are unchanged. Useful for making a region fully opaque or
   * transparent in a single call.
   *
   * `alpha` is clamped to [0, 255].
   */
  setAlpha(alpha: number): this {
    setBitmapAlpha(this.raw, alpha);
    return this;
  }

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
  sharpen(scratch: Uint8Array, out: Uint8Array, options?: Readonly<BitmapSharpenOptions>): void {
    sharpenBitmap(out, scratch, this.raw, options);
  }

  /**
   * Applies a full 2×3 affine transform to the `source` region, writing into
   * `dest`. The `matrix` is a 6-element array `[a, b, c, d, e, f]` representing:
   *
   * ```
   *   [ a  c  e ]
   *   [ b  d  f ]
   * ```
   *
   * Maps each destination pixel centre (x + 0.5, y + 0.5) into source-region
   * coordinates. The nearest pixel is the containing cell, with boundary ties
   * going toward positive infinity. Interpolation uses integer sample centres,
   * so subtract 0.5 from each mapped coordinate before computing weights.
   *
   * Sampling defaults to bilinear. Out-of-bounds source positions are
   * resolved with edgeMode (default 'transparent').
   *
   * `dest` must not alias `source` when their regions overlap.
   */
  transform(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    matrix: Readonly<[number, number, number, number, number, number]>,
    edgeMode?: BitmapEdgeMode,
    sampleMode?: BitmapResizeMode,
  ): void {
    transformBitmap(this.raw, source instanceof Entity ? source.raw : source, matrix, edgeMode, sampleMode);
  }

  /**
   * Applies a full 3×3 projective (homography) warp to `source`, writing into
   * `dest`. The `matrix` is a 9-element row-major array representing:
   *
   * ```
   *   [ m0  m1  m2 ]
   *   [ m3  m4  m5 ]
   *   [ m6  m7  m8 ]
   * ```
   *
   * For each `dest` pixel `(x, y)`, the inverse matrix is applied as:
   *
   * ```
   *   w   = m6*x + m7*y + m8
   *   srcX = (m0*x + m1*y + m2) / w
   *   srcY = (m3*x + m4*y + m5) / w
   * ```
   *
   * This is an inverse-mapping (destination-driven) warp, so every output pixel
   * is filled by sampling `source`. Out-of-bounds source positions are resolved
   * with `edgeMode` (default `'transparent'`). Sampling quality is controlled
   * by `sampleMode` (default `'bilinear'`).
   *
   * Pass the **inverse** of the forward transform: if you want to map source
   * points into dest, compute the forward matrix and invert it before passing.
   *
   * `dest` must not alias `source` when their regions overlap.
   */
  warp(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    matrix: Readonly<[number, number, number, number, number, number, number, number, number]>,
    edgeMode?: BitmapEdgeMode,
    sampleMode?: BitmapResizeMode,
  ): void {
    warpBitmap(this.raw, source instanceof Entity ? source.raw : source, matrix, edgeMode, sampleMode);
  }

  /**
   * Warps `source` into `dest` by mapping its four corners to the four corners of
   * `dstQuad`. This is a perspective warp (homography) defined by 4 destination
   * points corresponding to the source corners in order: top-left, top-right,
   * bottom-right, bottom-left.
   *
   * `dstQuad` is an 8-element array `[x0, y0, x1, y1, x2, y2, x3, y3]` in
   * destination-region-local coordinates. The source corners are mapped from the
   * full `source` region in the same order.
   *
   * Internally computes the homography from source corners to `dstQuad` corners,
   * inverts it, and delegates to `warpBitmap`. Edge and sample modes follow the
   * same rules as `warpBitmap`.
   *
   * `dest` must not alias `source` when their regions overlap.
   */
  warpQuad(
    source: BitmapRegion | Readonly<BitmapRegionRaw>,
    dstQuad: Readonly<[number, number, number, number, number, number, number, number]>,
    edgeMode?: BitmapEdgeMode,
    sampleMode?: BitmapResizeMode,
  ): void {
    warpBitmapQuad(this.raw, source instanceof Entity ? source.raw : source, dstQuad, edgeMode, sampleMode);
  }

  /**
   * Writes `pixels` into `dest`, overwriting existing content.
   * `pixels` must be at least `dest.width * dest.height * 4` bytes in
   * row-major RGBA order.
   */
  writePixels(pixels: Readonly<Uint8Array>): void {
    writeBitmapPixels(this.raw, pixels);
  }

  /**
   * Writes `pixels` into `dest`, overwriting existing content. Each entry is a
   * packed `0xRRGGBBAA` color (the form `setBitmapPixel` takes), read in
   * row-major order. `pixels` must hold at least `dest.width * dest.height`
   * entries. This is the color-per-element counterpart to `writeBitmapPixels`.
   */
  writePixels32(pixels: ArrayLike<number>): void {
    writeBitmapPixels32(this.raw, pixels);
  }
}
