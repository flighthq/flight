import { createPath, flattenPath, getPathBounds } from '@flighthq/path/contract';

import type {
  GlyphHinting,
  GlyphMetrics,
  GlyphOutlineSource,
  GlyphRasterizeOptions,
  GlyphRasterizedBitmap,
  HostGlyphRasterizerCapability,
} from './types.ts';

export function allocateGlyphRasterizerBackendFromGlyphOutlineSource(
  source: GlyphOutlineSource,
): HostGlyphRasterizerCapability {
  const out = {} as HostGlyphRasterizerCapability;
  initializeGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  return out;
}

export function allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(
  source: GlyphOutlineSource,
): HostGlyphRasterizerCapability {
  const out = {} as HostGlyphRasterizerCapability;
  initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  return out;
}

// Adapts an index-keyed vector font into the codepoint-keyed rasterizer consumed by glyphatlas. The
// adapter is bound to one source, so callers can install it on one GlyphAtlas through
// `GlyphAtlasOptions.rasterizerBackend` without changing the process-wide backend. Rasterization is a
// portable 4x4 coverage scan over flattened contours: it needs no DOM/canvas and therefore works for
// imported fonts in browser, worker, native-host, and headless environments alike. It does not hint:
// GlyphRasterizeOptions.hinting is left unapplied, as by a host rasterizer that cannot hint, so a
// bundle that never references the hinted constructors sheds the grid fitter.
// initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource applies it.
export function initializeGlyphRasterizerBackendFromGlyphOutlineSource(
  out: HostGlyphRasterizerCapability,
  source: GlyphOutlineSource,
): void {
  out.measureMetrics = (options): GlyphMetrics | null => {
    const metrics = source.getGlyphOutlineMetrics();
    const scale = resolveGlyphOutlineScale(metrics.unitsPerEm, options.fontSize);
    if (scale === null) return null;
    return {
      ascent: metrics.ascent * scale,
      descent: metrics.descent * scale,
      lineGap: metrics.lineGap * scale,
    };
  };
  out.rasterize = (codePoint, options): GlyphRasterizedBitmap | null => {
    return rasterizeGlyphOutlineSource(source, codePoint, options, null);
  };
}

// The outline rasterizer backend with grid fitting: GlyphRasterizeOptions.hinting 'light' snaps
// horizontal edges to whole pixel rows and 'full' also snaps vertical edges and rounds the advance.
// It is otherwise initializeGlyphRasterizerBackendFromGlyphOutlineSource. The fitter is referenced only
// from here, so an unhinted bundle does not carry it.
export function initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource(
  out: HostGlyphRasterizerCapability,
  source: GlyphOutlineSource,
): void {
  initializeGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  out.rasterize = (codePoint, options) => {
    return rasterizeGlyphOutlineSource(source, codePoint, options, fitGlyphOutlineContoursToGrid);
  };
}

// Fits flattened contours (design units) to the pixel grid for one hinting level and shifts them right
// by offsetX pixels, in place, returning their extent.
type GlyphOutlineGridFit = (
  contours: number[][],
  scale: number,
  hinting: GlyphHinting,
  offsetX: number,
) => [number, number, number, number] | null;

// The (pixel, snapped pixel) anchors of one axis: the coordinates of segments that run along the other
// axis, rounded to whole pixels. axis is 0 for x (vertical edges) and 1 for y (horizontal edges). Sorted
// and unique by pixel coordinate; empty when the axis is not fitted.
function collectGlyphOutlineGridAnchors(
  contours: readonly (readonly number[])[],
  scale: number,
  axis: 0 | 1,
  enabled: boolean,
): [number, number][] {
  const anchors: [number, number][] = [];
  if (!enabled) return anchors;
  const across = 1 - axis;
  for (const contour of contours) {
    const pointCount = (contour.length / 2) | 0;
    if (pointCount < 2) continue;
    let from = pointCount - 1;
    for (let to = 0; to < pointCount; to++) {
      const along = (contour[to * 2 + axis] - contour[from * 2 + axis]) * scale;
      const run = (contour[to * 2 + across] - contour[from * 2 + across]) * scale;
      if (Math.abs(along) <= GRID_EDGE_TOLERANCE && Math.abs(run) >= GRID_EDGE_MIN_RUN) {
        const value = contour[to * 2 + axis] * scale;
        anchors.push([value, Math.round(value)]);
      }
      from = to;
    }
  }
  anchors.sort((a, b) => a[0] - b[0]);
  const unique: [number, number][] = [];
  for (const anchor of anchors) {
    const last = unique[unique.length - 1];
    if (last === undefined || Math.abs(anchor[0] - last[0]) > GRID_EDGE_TOLERANCE) unique.push(anchor);
  }
  return unique;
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

// Fits flattened contours (design units) to the pixel grid for hinting, shifts them right by offsetX
// pixels, and returns their extent. Edge coordinates snap to whole pixels; every other point is
// interpolated between the snapped edges around it, so curves keep their shape.
function fitGlyphOutlineContoursToGrid(
  contours: number[][],
  scale: number,
  hinting: GlyphHinting,
  offsetX: number,
): [number, number, number, number] | null {
  const rows = collectGlyphOutlineGridAnchors(contours, scale, 1, hinting !== 'none');
  const columns = collectGlyphOutlineGridAnchors(contours, scale, 0, hinting === 'full');
  let extent: [number, number, number, number] | null = null;
  for (const contour of contours) {
    for (let index = 0; index + 1 < contour.length; index += 2) {
      const x = (mapGlyphOutlineGridCoordinate(columns, contour[index] * scale) + offsetX) / scale;
      const y = mapGlyphOutlineGridCoordinate(rows, contour[index + 1] * scale) / scale;
      contour[index] = x;
      contour[index + 1] = y;
      extent =
        extent === null
          ? [x, y, x, y]
          : [Math.min(extent[0], x), Math.min(extent[1], y), Math.max(extent[2], x), Math.max(extent[3], y)];
    }
  }
  return extent;
}

// Moves one pixel coordinate with the anchors around it: onto an anchor's snapped value, linearly
// between two anchors, or by the nearest anchor's shift beyond the outermost ones.
function mapGlyphOutlineGridCoordinate(anchors: readonly (readonly [number, number])[], value: number): number {
  if (anchors.length === 0) return value;
  const first = anchors[0];
  const last = anchors[anchors.length - 1];
  if (value <= first[0]) return value + (first[1] - first[0]);
  if (value >= last[0]) return value + (last[1] - last[0]);
  let upper = 0;
  while (anchors[upper][0] < value) upper++;
  const low = anchors[upper - 1];
  const high = anchors[upper];
  if (high[0] - low[0] <= GRID_EDGE_TOLERANCE) return low[1];
  return low[1] + ((value - low[0]) * (high[1] - low[1])) / (high[0] - low[0]);
}

function rasterizeGlyphOutlineSource(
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

function resolveGlyphOutlineScale(unitsPerEm: number, fontSize: number): number | null {
  if (!(unitsPerEm > 0) || !(fontSize > 0) || !Number.isFinite(unitsPerEm) || !Number.isFinite(fontSize)) return null;
  return fontSize / unitsPerEm;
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

// A segment within this many pixels of level is an edge the grid fitting snaps.
const GRID_EDGE_TOLERANCE = 0.02;
// An edge shorter than this many pixels is a curve's turning point, not a stem or alignment edge.
const GRID_EDGE_MIN_RUN = 0.25;
const RASTER_GUARD = 1;
const RASTER_SAMPLE_AXIS = 4;
