import type { MatrixLike, RectangleLike, Vector2Like } from '@flighthq/geometry/contract';

import type { RasterScaleMode } from './types/RasterScaleMode.ts';

// Where a raster drawn over `raster` (a rectangle from computeRasterRectangle) lands: its corner mapped
// through `transform`. A transform that only translates puts that corner on whole display pixels as well,
// so the texel grid lands on the device grid rather than between pixels; a scaled or rotated transform
// cannot be snapped and maps unchanged.
export function computeRasterOrigin(
  out: Vector2Like,
  transform: Readonly<MatrixLike>,
  raster: Readonly<RectangleLike>,
  displayPixelRatio: number,
): void {
  const x = transform.tx + transform.a * raster.x + transform.c * raster.y;
  const y = transform.ty + transform.b * raster.x + transform.d * raster.y;
  const translationOnly = transform.a === 1 && transform.b === 0 && transform.c === 0 && transform.d === 1;
  if (!translationOnly || displayPixelRatio <= 0) {
    out.x = x;
    out.y = y;
    return;
  }
  out.x = Math.round(x * displayPixelRatio) / displayPixelRatio;
  out.y = Math.round(y * displayPixelRatio) / displayPixelRatio;
}

// The device pixels per unit a node rasterizes at: the display's displayPixelRatio under 'display', or the
// node's rasterScale under 'fixed'. A fixed scale that is not a finite positive number falls back to the
// display ratio, as an unset one would.
export function computeRasterPixelRatio(mode: RasterScaleMode, rasterScale: number, displayPixelRatio: number): number {
  if (mode === 'fixed' && Number.isFinite(rasterScale) && rasterScale > 0) return rasterScale;
  return displayPixelRatio;
}

// The device pixels per unit a shape rasterizes at along each axis, written to `out`: under 'screen' the
// node's on-screen scale (the length of `transform`'s x and y axes) times displayPixelRatio, so a magnified
// shape stays sharp; under the other modes both axes take computeRasterPixelRatio. Each axis is then capped
// so a raster of `bounds` stays within `maxDimension` device pixels, the device's largest texture, after
// growing to whole pixels.
export function computeRasterPixelScale(
  out: Vector2Like,
  mode: RasterScaleMode,
  rasterScale: number,
  transform: Readonly<MatrixLike>,
  displayPixelRatio: number,
  bounds: Readonly<RectangleLike>,
  maxDimension: number,
): void {
  const ratio = computeRasterPixelRatio(mode, rasterScale, displayPixelRatio);
  let x = ratio;
  let y = ratio;
  if (mode === 'screen') {
    const axis = (a: number, b: number): number => {
      const scale = Math.hypot(a, b) * displayPixelRatio;
      return Number.isFinite(scale) && scale > 0 ? scale : displayPixelRatio;
    };
    x = axis(transform.a, transform.b);
    y = axis(transform.c, transform.d);
  }
  // Growing to whole pixels adds at most one pixel at each edge.
  if (maxDimension > 2) {
    if (bounds.width > 0) x = Math.min(x, (maxDimension - 2) / bounds.width);
    if (bounds.height > 0) y = Math.min(y, (maxDimension - 2) / bounds.height);
  }
  out.x = x;
  out.y = y;
}

// The local rectangle a raster of `bounds` covers at pixelRatioX by pixelRatioY device pixels per unit:
// `bounds` grown outward to whole raster pixels on each axis, so the raster is exactly width * pixelRatioX by
// height * pixelRatioY whole pixels and each texel maps onto one pixel cell of the local grid at that scale.
// Drawing the raster over this rectangle neither stretches it nor places its origin between pixels. `out`
// may alias `bounds`.
export function computeRasterRectangle(
  out: RectangleLike,
  bounds: Readonly<RectangleLike>,
  pixelRatioX: number,
  pixelRatioY: number,
): void {
  const left = Math.floor(bounds.x * pixelRatioX);
  const top = Math.floor(bounds.y * pixelRatioY);
  const right = Math.ceil((bounds.x + bounds.width) * pixelRatioX);
  const bottom = Math.ceil((bounds.y + bounds.height) * pixelRatioY);
  out.x = left / pixelRatioX;
  out.y = top / pixelRatioY;
  out.width = (right - left) / pixelRatioX;
  out.height = (bottom - top) / pixelRatioY;
}
