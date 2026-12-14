import { createPath, flattenPath, getPathBounds } from '@flighthq/path/contract';

import type { GlyphHinting, GlyphOutlineSource, GlyphRasterizeOptions, GlyphRasterizedBitmap } from './types.ts';

// Package-private: the portable coverage scan shared by the unhinted and hinted outline rasterizer
// backends. Grid fitting reaches it only as fitGrid, so a backend built without hinting never imports
// the fitter.

// Fits flattened contours (design units) to the pixel grid for one hinting level and shifts them right
// by offsetX pixels, in place, returning their extent.
export type GlyphOutlineGridFit = (
  contours: number[][],
  scale: number,
  hinting: GlyphHinting,
  offsetX: number,
) => [number, number, number, number] | null;

export function rasterizeGlyphOutlineSource(
  source: GlyphOutlineSource,
  codePoint: number,
  options: Readonly<GlyphRasterizeOptions>,
  fitGrid: GlyphOutlineGridFit | null,
): GlyphRasterizedBitmap | null {
  const glyphIndex = source.getGlyphOutlineIndexForCodePoint(codePoint);
  if (glyphIndex < 0) return null;

  const metrics = source.getGlyphOutlineMetrics();
  const scale = resolveGlyphOutlineScale(metrics.unitsPerEm, options.fontSize);
  if (scale === null) return null;

  const path = createPath();
  if (!source.getGlyphOutline(path, glyphIndex)) return null;
  const designAdvance = source.getGlyphOutlineAdvance(glyphIndex) * scale;
  if (!Number.isFinite(designAdvance)) return null;
  const antialiasing = options.antialiasing ?? 'greyscale';
  const hinting = fitGrid === null ? 'none' : (options.hinting ?? 'none');
  const offsetX = options.subpixelOffsetX ?? 0;
  if (!(offsetX >= 0 && offsetX < 1)) return null;
  const advance = hinting === 'full' ? Math.round(designAdvance) : designAdvance;

  const bounds = { height: 0, width: 0, x: 0, y: 0 };
  if (!getPathBounds(path, bounds) || bounds.width === 0 || bounds.height === 0) {
    return { advance, bearingX: 0, bearingY: 0, height: 0, pixels: new Uint8Array(), width: 0 };
  }

  // Flatten once at quarter-pixel precision in design units. Sampling the Path helper directly would
  // flatten every curve again for every subpixel and turn raster cost into pixels × path decoding.
  const contours = flattenPath(path, 0.25 / scale);
  // An exact, unshifted raster keeps the Path bounds; a fitted or shifted one moves points by under a
  // pixel, so its grid comes from the moved points themselves.
  let extent: [number, number, number, number] | null = [
    bounds.x,
    bounds.y,
    bounds.x + bounds.width,
    bounds.y + bounds.height,
  ];
  if (hinting !== 'none' || offsetX !== 0) {
    extent =
      fitGrid !== null && hinting !== 'none'
        ? fitGrid(contours, scale, hinting, offsetX)
        : shiftGlyphOutlineContours(contours, scale, offsetX);
  }
  if (extent === null) return null;
  const left = Math.floor(extent[0] * scale) - RASTER_GUARD;
  const top = Math.floor(extent[1] * scale) - RASTER_GUARD;
  const right = Math.ceil(extent[2] * scale) + RASTER_GUARD;
  const bottom = Math.ceil(extent[3] * scale) + RASTER_GUARD;
  const width = right - left;
  const height = bottom - top;
  if (width <= 0 || height <= 0) return null;

  const sampleAxis = antialiasing === 'none' ? 1 : RASTER_SAMPLE_AXIS;
  const sampleCount = sampleAxis * sampleAxis;
  const pixels = new Uint8Array(width * height * 4);
  for (let pixelY = 0; pixelY < height; pixelY++) {
    for (let pixelX = 0; pixelX < width; pixelX++) {
      let covered = 0;
      for (let sampleY = 0; sampleY < sampleAxis; sampleY++) {
        const y = (top + pixelY + (sampleY + 0.5) / sampleAxis) / scale;
        for (let sampleX = 0; sampleX < sampleAxis; sampleX++) {
          const x = (left + pixelX + (sampleX + 0.5) / sampleAxis) / scale;
          if (containsFlattenedGlyphOutlinePoint(contours, path.winding, x, y)) covered++;
        }
      }
      if (covered === 0) continue;
      const offset = (pixelY * width + pixelX) * 4;
      pixels[offset] = 0xff;
      pixels[offset + 1] = 0xff;
      pixels[offset + 2] = 0xff;
      pixels[offset + 3] = Math.round((covered * 0xff) / sampleCount);
    }
  }
  return { advance, bearingX: left, bearingY: -top, height, pixels, width };
}

function containsFlattenedGlyphOutlinePoint(
  contours: readonly (readonly number[])[],
  winding: 'evenOdd' | 'nonZero',
  x: number,
  y: number,
): boolean {
  let crossings = 0;
  for (const contour of contours) {
    const pointCount = (contour.length / 2) | 0;
    if (pointCount < 2) continue;
    let fromX = contour[(pointCount - 1) * 2];
    let fromY = contour[(pointCount - 1) * 2 + 1];
    for (let pointIndex = 0; pointIndex < pointCount; pointIndex++) {
      const toX = contour[pointIndex * 2];
      const toY = contour[pointIndex * 2 + 1];
      if ((fromY <= y && toY > y) || (toY <= y && fromY > y)) {
        const crossingX = fromX + ((y - fromY) * (toX - fromX)) / (toY - fromY);
        if (x < crossingX) crossings += toY > fromY ? 1 : -1;
      }
      fromX = toX;
      fromY = toY;
    }
  }
  return winding === 'evenOdd' ? (Math.abs(crossings) & 1) !== 0 : crossings !== 0;
}

// Shifts flattened contours (design units) right by offsetX pixels and returns their extent.
function shiftGlyphOutlineContours(
  contours: number[][],
  scale: number,
  offsetX: number,
): [number, number, number, number] | null {
  let extent: [number, number, number, number] | null = null;
  for (const contour of contours) {
    for (let index = 0; index + 1 < contour.length; index += 2) {
      const x = (contour[index] * scale + offsetX) / scale;
      const y = contour[index + 1];
      contour[index] = x;
      extent =
        extent === null
          ? [x, y, x, y]
          : [Math.min(extent[0], x), Math.min(extent[1], y), Math.max(extent[2], x), Math.max(extent[3], y)];
    }
  }
  return extent;
}

export function resolveGlyphOutlineScale(unitsPerEm: number, fontSize: number): number | null {
  if (!(unitsPerEm > 0) || !(fontSize > 0) || !Number.isFinite(unitsPerEm) || !Number.isFinite(fontSize)) return null;
  return fontSize / unitsPerEm;
}

const RASTER_GUARD = 1;
const RASTER_SAMPLE_AXIS = 4;
