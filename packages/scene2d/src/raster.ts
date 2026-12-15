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

// The local rectangle a raster of `bounds` covers at `pixelRatio` device pixels per unit: `bounds` grown
// outward to whole raster pixels, so the raster is exactly width * pixelRatio by height * pixelRatio whole
// pixels and each texel maps onto one pixel cell of the local grid at that scale. Drawing the raster over
// this rectangle neither stretches it nor places its origin between pixels. `out` may alias `bounds`.
export function computeRasterRectangle(out: RectangleLike, bounds: Readonly<RectangleLike>, pixelRatio: number): void {
  const left = Math.floor(bounds.x * pixelRatio);
  const top = Math.floor(bounds.y * pixelRatio);
  const right = Math.ceil((bounds.x + bounds.width) * pixelRatio);
  const bottom = Math.ceil((bounds.y + bounds.height) * pixelRatio);
  out.x = left / pixelRatio;
  out.y = top / pixelRatio;
  out.width = (right - left) / pixelRatio;
  out.height = (bottom - top) / pixelRatio;
}
