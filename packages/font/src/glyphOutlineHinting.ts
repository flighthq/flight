import { rasterizeGlyphOutlineSource } from './glyphOutlineRaster.ts';
import { initializeGlyphRasterizerBackendFromGlyphOutlineSource } from './glyphOutlineSource.ts';
import type { GlyphHinting, GlyphOutlineSource, HostGlyphRasterizerCapability } from './types.ts';

export function allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(
  source: GlyphOutlineSource,
): HostGlyphRasterizerCapability {
  const out = {} as HostGlyphRasterizerCapability;
  initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  return out;
}

// The outline rasterizer backend with grid fitting: GlyphRasterizeOptions.hinting 'light' snaps
// horizontal edges to whole pixel rows and 'full' also snaps vertical edges and rounds the advance.
// It is otherwise initializeGlyphRasterizerBackendFromGlyphOutlineSource, which leaves hinting out so an
// unhinted atlas does not carry the fitter.
export function initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource(
  out: HostGlyphRasterizerCapability,
  source: GlyphOutlineSource,
): void {
  initializeGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  out.rasterize = (codePoint, options) => {
    return rasterizeGlyphOutlineSource(source, codePoint, options, fitGlyphOutlineContoursToGrid);
  };
}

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

// A segment within this many pixels of level is an edge the grid fitting snaps.
const GRID_EDGE_TOLERANCE = 0.02;
// An edge shorter than this many pixels is a curve's turning point, not a stem or alignment edge.
const GRID_EDGE_MIN_RUN = 0.25;
