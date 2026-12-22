import type { Matrix } from '@flighthq/geometry/contract';
import { createMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import type { PathWinding } from '@flighthq/path/contract';
import type { StrokeCap, StrokeJoin } from '@flighthq/path/contract';
import type { Path } from '@flighthq/path/contract';
import { appendPathLineTo, appendPathMoveTo, createPath, flattenPath, PathCommand } from '@flighthq/path/contract';

import { compactStrokePath } from './compactStrokePath.ts';
import type {
  Scale9Mapper,
  Scale9ShapePaintExplanation,
  Scale9ShapePaintRemap,
  ShapeCommandToken,
} from './contract.shape-types.ts';
import {
  getScale9ShapePaintCommands,
  hasScale9ShapePaintSplit,
  setScale9ShapePaintCommand,
  setScale9ShapePaintSplit,
} from './scale9ShapeCommands.ts';
import { writeShapeGeometryCommandEnd } from './shapeCommandGeometry.ts';
import { appendShapeGeometryCommand, getPathCommandOperandCount } from './shapeFill.ts';

// Nine-slice paint mapping: a nine-sliced shape looks as if drawn at its natural size, cut into nine
// regions by the grid and each region scaled on its own, paint included. Geometry under a gradient or
// texture fill is split at the grid and each piece carries its region's paint transform. Opt in with
// `registerScale9ShapePaintCommands`; without it the mapper reaches none of this module.

// Why paint in `commands` would be left unmapped by `mapScale9ShapeCommands` under `mapper`. Solid
// fills and strokes never need mapping and are not reported. Geometry the split cannot cut under mapped
// paint is drawn whole under the authored paint and reported by command key; triangles under a texture
// fill that carry texture coordinates take their paint from them and are not.
export function explainScale9ShapePaint(
  commands: readonly ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
): Scale9ShapePaintExplanation {
  const handlers = getScale9ShapePaintCommands();
  const grid = mapper.grid ?? null;
  const splits = grid !== null && hasScale9ShapePaintSplit();
  const regions = splits ? createScale9PaintRegions(mapper, grid.x, grid.y, grid.width, grid.height) : null;
  const refusedPaintKeys: string[] = [];
  const unmappedPaintKeys: string[] = [];
  const unsplitGeometryKeys: string[] = [];
  let hasPaint = false;
  let fill: string | null = null;
  let line: ShapeCommandToken[] | null = null;
  let index = 0;
  while (index + 1 < commands.length) {
    const key = commands[index] as string;
    const end = getCommandEnd(commands, index);
    const handler = handlers.get(key);
    if (FILL_KEYS.includes(key) || (handler !== undefined && !key.startsWith('line'))) {
      fill = handler !== undefined ? key : null;
    }
    line = trackLine(line, key, commands, index, end);
    if (
      splits &&
      handler === undefined &&
      !GEOMETRY_KEYS.includes(key) &&
      !FILL_KEYS.includes(key) &&
      !LINE_KEYS.includes(key) &&
      !SCALE9_SHAPE_PAINT_KEYS.includes(key) &&
      !unsplitGeometryKeys.includes(key)
    ) {
      const stroked = line !== null && handlers.has(line[getLinePaintStart(line)] as string);
      const filled =
        fill !== null && !(key === 'drawTriangles' && fill === 'beginTextureFill' && hasUvs(commands, index));
      if (stroked || filled) unsplitGeometryKeys.push(key);
    }
    if (handler !== undefined || SCALE9_SHAPE_PAINT_KEYS.includes(key)) {
      hasPaint = true;
      if (handler === undefined && !unmappedPaintKeys.includes(key)) unmappedPaintKeys.push(key);
      if (
        regions !== null &&
        handler !== undefined &&
        !refusedPaintKeys.includes(key) &&
        isScale9StrokeRefused(commands.slice(index, end), regions, handler)
      ) {
        refusedPaintKeys.push(key);
      }
    }
    index = end;
  }
  const missingGrid = hasPaint && grid === null;
  const missingSplit = hasPaint && !hasScale9ShapePaintSplit();
  return {
    complete:
      unmappedPaintKeys.length === 0 &&
      refusedPaintKeys.length === 0 &&
      unsplitGeometryKeys.length === 0 &&
      !missingGrid &&
      !missingSplit,
    missingGrid,
    missingSplit,
    refusedPaintKeys,
    unmappedPaintKeys,
    unsplitGeometryKeys,
  };
}

// Composes a region's transform into a `beginGradientFill`'s matrix; a missing matrix is the identity.
export function mapScale9ShapeGradientFillPaint(
  out: ShapeCommandToken[],
  argumentIndex: number,
  region: Readonly<Matrix>,
): void {
  composePaintMatrix(out, argumentIndex + 3, region);
}

// Composes a region's transform into a `lineGradientStyle`'s matrix; a missing matrix is the identity.
export function mapScale9ShapeGradientLinePaint(
  out: ShapeCommandToken[],
  argumentIndex: number,
  region: Readonly<Matrix>,
): void {
  composePaintMatrix(out, argumentIndex + 4, region);
}

// Composes a region's transform into a `beginTextureFill`'s matrix; a missing matrix is the identity.
export function mapScale9ShapeTextureFillPaint(
  out: ShapeCommandToken[],
  argumentIndex: number,
  region: Readonly<Matrix>,
): void {
  composePaintMatrix(out, argumentIndex + 1, region);
}

// Composes a region's transform into a `lineTextureStyle`'s matrix; a missing matrix is the identity.
export function mapScale9ShapeTextureLinePaint(
  out: ShapeCommandToken[],
  argumentIndex: number,
  region: Readonly<Matrix>,
): void {
  composePaintMatrix(out, argumentIndex + 1, region);
}

// Registers how one paint command's paint transform maps into a nine-slice region, and installs the
// split strategy so the mapper slices geometry under it.
export function registerScale9ShapePaintCommand(key: string, remap: Scale9ShapePaintRemap): void {
  setScale9ShapePaintCommand(key, remap);
  if (!hasScale9ShapePaintSplit()) setScale9ShapePaintSplit(splitScale9ShapePaint);
}

// Registers every built-in paint handler: gradient and texture fills and strokes.
export function registerScale9ShapePaintCommands(): void {
  registerScale9ShapePaintCommand('beginGradientFill', mapScale9ShapeGradientFillPaint);
  registerScale9ShapePaintCommand('beginTextureFill', mapScale9ShapeTextureFillPaint);
  registerScale9ShapePaintCommand('lineGradientStyle', mapScale9ShapeGradientLinePaint);
  registerScale9ShapePaintCommand('lineTextureStyle', mapScale9ShapeTextureLinePaint);
}

// Splits geometry under each registered paint at `mapper`'s grid. Under a fill paint every non-empty
// region fills its clipped piece under a copy of the paint whose transform carries the region's
// mapping, and a stroke over that geometry is drawn afterwards from the unsplit geometry, so the cuts
// are never stroked. Under a line paint the centreline is cut at the grid and each piece is stroked
// under its region's paint at the authored thickness. A radial gradient stroke whose region paint is
// not a similarity is instead outlined once at laid-out size and the outline filled region by region,
// since a stroke's paint shares its pen's transform and would keep the rings round. Solid fills and
// strokes are left whole.
export function splitScale9ShapePaint(
  out: ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
): void {
  const grid = mapper.grid ?? null;
  if (grid === null) return;
  const regions = createScale9PaintRegions(mapper, grid.x, grid.y, grid.width, grid.height);
  const tolerance = getFlattenTolerance(regions);
  splitFillPaint(out, regions, tolerance, handlers);
  for (const key of handlers.keys()) {
    if (key.startsWith('line')) {
      splitLinePaint(out, mapper, regions, tolerance, handlers);
      return;
    }
  }
}

// Splits each fill group under a registered fill paint; strokes over it are drawn afterwards from the
// unsplit geometry.
function splitFillPaint(
  out: ShapeCommandToken[],
  regions: readonly Scale9PaintRegion[],
  tolerance: number,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
): void {
  const source = out.slice();
  out.length = 0;
  let line: ShapeCommandToken[] | null = null;
  const pen = { x: 0, y: 0 };
  let index = 0;
  while (index + 1 < source.length) {
    const key = source[index] as string;
    const end = getCommandEnd(source, index);
    const handler = key.startsWith('line') ? undefined : handlers.get(key);
    if (handler === undefined) {
      line = trackLine(line, key, source, index, end);
      trackPen(pen, key, source, index);
      pushRange(out, source, index, end);
      index = end;
      continue;
    }
    const groupEnd = findFillGroupEnd(source, end, handlers);
    const startX = pen.x;
    const startY = pen.y;
    let hasStroke = line !== null;
    const path = createPath();
    path.commands.push(PathCommand.MOVE_TO);
    path.data.push(pen.x, pen.y);
    const unsplit: number[] = [];
    for (let at = end; at < groupEnd; at = getCommandEnd(source, at)) {
      const name = source[at] as string;
      if (GEOMETRY_KEYS.includes(name)) appendShapeGeometryCommand(path, name, source, at + 2);
      else if (!LINE_KEYS.includes(name)) unsplit.push(at);
      hasStroke ||= LINE_KEYS.includes(name);
      trackPen(pen, name, source, at);
    }
    const winding: PathWinding = path.winding;
    const pieces = splitSubpaths(getPathSubpaths(path), regions, false);
    if (line !== null) pushCommand(out, 'endStroke', []);
    for (let r = 0; r < regions.length; r++) {
      if (pieces.whole[r].length === 0 && pieces.cut[r].length === 0) continue;
      const paint = source.slice(index, end);
      handler(paint, 2, regions[r].transform);
      for (const token of paint) out.push(token);
      pushDrawPath(out, pieces.whole[r], pieces.cut[r], winding);
      pushCommand(out, 'endFill', []);
    }
    // Geometry the split cannot cut, such as triangles, is left whole to its registered nine-slice
    // rule under the authored paint: triangles carry their paint in their texture coordinates.
    if (unsplit.length > 0) {
      pushRange(out, source, index, end);
      for (const at of unsplit) pushRange(out, source, at, getCommandEnd(source, at));
      pushCommand(out, 'endFill', []);
    }
    if (hasStroke) {
      if (line !== null) for (const token of line) out.push(token);
      pushCommand(out, 'moveTo', [startX, startY]);
      pushRange(out, source, end, groupEnd);
      for (let at = end; at < groupEnd; at = getCommandEnd(source, at)) {
        line = trackLine(line, source[at] as string, source, at, getCommandEnd(source, at));
      }
    } else {
      pushCommand(out, 'moveTo', [pen.x, pen.y]);
    }
    index = groupEnd;
  }
}

// Drops the paint handler registered for `key`; the split strategy goes with the last handler, so
// geometry-only mapping reaches no slicing code.
export function unregisterScale9ShapePaintCommand(key: string): void {
  setScale9ShapePaintCommand(key, null);
  if (getScale9ShapePaintCommands().size === 0) setScale9ShapePaintSplit(null);
}

// One subpath of a geometry run, opening with a move, and the bounds of every operand it carries.
interface Scale9Subpath {
  verbs: number[];
  data: number[];
  left: number;
  top: number;
  right: number;
  bottom: number;
}

interface Scale9PaintRegion {
  left: number;
  top: number;
  right: number;
  bottom: number;
  transform: Matrix;
}

// The centreline of `contours` at laid-out size, outlined at the authored thickness of the radial
// gradient stroke `line`, for a stroke some region's paint stretches unevenly. Each contour gains a
// vertex where it crosses a cut, so the piecewise layout moves it exactly, and the outline is taken from
// the whole laid-out centreline, so joins across a cut are the joins the stroke would draw.
function getRadialStrokeOutline(
  line: readonly ShapeCommandToken[],
  contours: readonly number[][],
  mapper: Readonly<Scale9Mapper>,
): number[][] {
  const grid = mapper.grid ?? null;
  if (grid === null) return [];
  const cutsX = [grid.x, grid.x + grid.width];
  const cutsY = [grid.y, grid.y + grid.height];
  const open = createPath();
  const loops = createPath();
  for (const contour of contours) {
    const count = contour.length / 2;
    if (count < 2) continue;
    const closed =
      count > 2 && contour[0] === contour[contour.length - 2] && contour[1] === contour[contour.length - 1];
    const points = [mapper.mapX(contour[0]), mapper.mapY(contour[1])];
    for (let k = 0; k + 1 < count; k++) {
      const x0 = contour[k * 2];
      const y0 = contour[k * 2 + 1];
      const x1 = contour[k * 2 + 2];
      const y1 = contour[k * 2 + 3];
      const crossings: number[] = [];
      for (const cut of cutsX) if ((x0 - cut) * (x1 - cut) < 0) crossings.push((cut - x0) / (x1 - x0));
      for (const cut of cutsY) if ((y0 - cut) * (y1 - cut) < 0) crossings.push((cut - y0) / (y1 - y0));
      crossings.sort((a, b) => a - b);
      for (const t of crossings) points.push(mapper.mapX(x0 + (x1 - x0) * t), mapper.mapY(y0 + (y1 - y0) * t));
      points.push(mapper.mapX(x1), mapper.mapY(y1));
    }
    // A closed contour is stroked as an open loop from the middle of its first segment back to it: the
    // two butt ends meet flush on a straight line and every corner, the start included, gets its join.
    if (closed) {
      const middleX = (points[0] + points[2]) / 2;
      const middleY = (points[1] + points[3]) / 2;
      points.splice(0, 2, middleX, middleY);
      points.push(middleX, middleY);
    }
    const centreline = closed ? loops : open;
    appendPathMoveTo(centreline, points[0], points[1]);
    for (let k = 2; k + 1 < points.length; k += 2) appendPathLineTo(centreline, points[k], points[k + 1]);
  }
  const caps = line[12] as string;
  const style = {
    width: line[2] as number,
    cap: (caps === 'none' ? 'butt' : caps) as StrokeCap,
    join: line[13] as StrokeJoin,
    miterLimit: line[14] as number,
  };
  const outline = flattenPath(compactStrokePath(open, style, 0.1), 0.1);
  for (const contour of flattenPath(compactStrokePath(loops, { ...style, cap: 'butt' }, 0.1), 0.1)) {
    outline.push(contour);
  }
  return outline;
}

// Whether the triangles command at `index` carries texture coordinates.
function hasUvs(commands: readonly ShapeCommandToken[], index: number): boolean {
  const uvs = commands[index + 4];
  return Array.isArray(uvs) && uvs.length > 0;
}

// Whether `line` is a radial gradient stroke whose paint some region composes into a matrix that is not
// a similarity, so a stroke cannot draw it: a stroke's paint shares its pen's transform.
function isRadialStrokeStretched(
  line: readonly ShapeCommandToken[],
  regions: readonly Scale9PaintRegion[],
  handler: Scale9ShapePaintRemap,
): boolean {
  if (line[0] !== 'lineGradientStyle' || line[3] !== 'radial') return false;
  for (const region of regions) {
    const paint = line.slice();
    handler(paint, 2, region.transform);
    const m = paint[6] as Matrix | null;
    if (m !== null && typeof m === 'object' && !isSimilarityMatrix(m)) return true;
  }
  return false;
}

// Whether the definition cannot be drawn for `line`: a stretched radial gradient stroke whose width the
// renderer resolves after mapping (any line scale mode but normal), so no outline of the right width can
// be built here. Such a stroke is refused, left out of the mapped stream, and reported by
// `explainScale9ShapePaint`.
function isScale9StrokeRefused(
  line: readonly ShapeCommandToken[],
  regions: readonly Scale9PaintRegion[],
  handler: Scale9ShapePaintRemap,
): boolean {
  return line[11] !== 'normal' && isRadialStrokeStretched(line, regions, handler);
}

function isSimilarityMatrix(m: Readonly<Matrix>): boolean {
  const epsilon = 1e-9 * Math.max(Math.abs(m.a), Math.abs(m.b), Math.abs(m.c), Math.abs(m.d), 1e-12);
  const rotation = Math.abs(m.a - m.d) <= epsilon && Math.abs(m.b + m.c) <= epsilon;
  const reflection = Math.abs(m.a + m.d) <= epsilon && Math.abs(m.b - m.c) <= epsilon;
  return rotation || reflection;
}

// Fills the part of a laid-out stroke outline inside `region` under the stroke's radial gradient carrying
// the region's mapping. The outline is taken back to natural size through the region's inverse, so the
// layout returns it exactly, and clipped there.
function pushRadialStrokeOutlinePiece(
  out: ShapeCommandToken[],
  line: readonly ShapeCommandToken[],
  outline: readonly number[][],
  region: Readonly<Scale9PaintRegion>,
  handler: Scale9ShapePaintRemap,
): void {
  const { a, d, tx, ty } = region.transform;
  if (a === 0 || d === 0) return;
  const natural: number[][] = [];
  for (const contour of outline) {
    const points: number[] = [];
    for (let k = 0; k + 1 < contour.length; k += 2) points.push((contour[k] - tx) / a, (contour[k + 1] - ty) / d);
    natural.push(points);
  }
  const pieces = clipContours(natural, region);
  // Every covered point of a stroke outline winds the same way, so pieces whose signed areas cancel
  // cover nothing: the region lies wholly inside the ring's hole or outside it.
  let area = 0;
  let extent = 0;
  for (const piece of pieces) {
    for (let k = 0; k + 1 < piece.length; k += 2) {
      const next = (k + 2) % piece.length;
      area += piece[k] * piece[next + 1] - piece[next] * piece[k + 1];
      extent = Math.max(extent, Math.abs(piece[k]), Math.abs(piece[k + 1]));
    }
  }
  if (pieces.length === 0 || Math.abs(area) <= 1e-9 * Math.max(extent * extent, 1)) return;
  const paint = line.slice();
  handler(paint, 2, region.transform);
  pushCommand(out, 'beginGradientFill', paint.slice(3, 10));
  pushDrawPath(out, [], pieces, 'nonZero');
  pushCommand(out, 'endFill', []);
}

// One axis's three regions as [start, end, scale, offset], the region's linear map.
function getAxisSpans(start: number, span: number, map: (value: number) => number): number[][] {
  const end = start + span;
  const linear = (p0: number, p1: number): number[] => {
    const m0 = map(p0);
    const scale = (map(p1) - m0) / (p1 - p0);
    return [scale, m0 - scale * p0];
  };
  const spans = [[-Infinity, start, ...linear(start - 1, start)]];
  if (span > 0) spans.push([start, end, ...linear(start, end)]);
  spans.push([end, Infinity, ...linear(end, end + 1)]);
  return spans;
}

// Cuts one flattened contour to a region as open polylines. A closed contour no cut touches stays
// closed, and a closed contour's pieces on either side of its start are joined, so no cut lands on
// an authored corner.
function clipPolylines(contour: readonly number[], region: Readonly<Scale9PaintRegion>): number[][] {
  const count = contour.length / 2;
  const closed = count > 2 && contour[0] === contour[contour.length - 2] && contour[1] === contour[contour.length - 1];
  const placement = getContourPlacement(contour, region);
  if (placement === OUTSIDE || count < 2) return [];
  if (placement === INSIDE) return [closed ? [...contour, NaN] : contour.slice()];
  const pieces: number[][] = [];
  let current: number[] | null = null;
  let whole = true;
  let startsAtOrigin = false;
  for (let k = 0; k + 1 < count; k++) {
    const segment = clipSegment(contour[k * 2], contour[k * 2 + 1], contour[k * 2 + 2], contour[k * 2 + 3], region);
    if (segment === null) {
      whole = false;
      current = null;
      continue;
    }
    const [t0, t1, x0, y0, x1, y1] = segment;
    if (t0 > 0 || t1 < 1) whole = false;
    if (current === null || t0 > 0) {
      current = [x0, y0];
      pieces.push(current);
      if (k === 0 && t0 === 0) startsAtOrigin = true;
    }
    current.push(x1, y1);
    if (t1 < 1) current = null;
  }
  if (closed && whole && pieces.length === 1) return [[...pieces[0], NaN]];
  if (closed && startsAtOrigin && current !== null && pieces.length > 1) {
    const first = pieces.shift()!;
    for (let k = 2; k < first.length; k++) current.push(first[k]);
  }
  return pieces;
}

// Liang-Barsky: the part of segment (x0, y0)-(x1, y1) inside the region as [t0, t1, x0, y0, x1, y1],
// or null.
function clipSegment(
  x0: number,
  y0: number,
  x1: number,
  y1: number,
  region: Readonly<Scale9PaintRegion>,
): number[] | null {
  const dx = x1 - x0;
  const dy = y1 - y0;
  let t0 = 0;
  let t1 = 1;
  for (let edge = 0; edge < 4; edge++) {
    const p = edge === 0 ? -dx : edge === 1 ? dx : edge === 2 ? -dy : dy;
    const q =
      edge === 0
        ? x0 - region.left
        : edge === 1
          ? region.right - x0
          : edge === 2
            ? y0 - region.top
            : region.bottom - y0;
    if (p === 0) {
      if (q < 0) return null;
    } else {
      const r = q / p;
      if (p < 0) t0 = Math.max(t0, r);
      else t1 = Math.min(t1, r);
    }
  }
  if (t0 > t1 || (t0 === t1 && (dx !== 0 || dy !== 0))) return null;
  return [t0, t1, x0 + dx * t0, y0 + dy * t0, x0 + dx * t1, y0 + dy * t1];
}

// Clips each closed contour to the region with Sutherland-Hodgman. A contour whose bounds miss the
// region is skipped, one whose bounds lie inside it is kept whole, and an edge the bounds already lie
// within costs no pass, so only the cuts a contour crosses are clipped.
function clipContours(contours: readonly number[][], region: Readonly<Scale9PaintRegion>): number[][] {
  const pieces: number[][] = [];
  for (const contour of contours) {
    let left = Infinity;
    let top = Infinity;
    let right = -Infinity;
    let bottom = -Infinity;
    for (let k = 0; k + 1 < contour.length; k += 2) {
      const x = contour[k];
      const y = contour[k + 1];
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      if (y > bottom) bottom = y;
    }
    const placement = getBoundsPlacement(left, top, right, bottom, region);
    if (placement === OUTSIDE || contour.length < 6) continue;
    let points = contour as number[];
    if (left < region.left) points = clipEdge(points, 0, region.left, 1);
    if (right > region.right) points = clipEdge(points, 0, region.right, -1);
    if (top < region.top) points = clipEdge(points, 1, region.top, 1);
    if (bottom > region.bottom) points = clipEdge(points, 1, region.bottom, -1);
    if (points.length >= 6) pieces.push(points);
  }
  return pieces;
}

// One Sutherland-Hodgman pass of flat points against the half-plane `side * (p[axis] - bound) >= 0`.
// Clipping a closed contour to a convex region keeps the winding number of every point inside it, so
// either fill rule still holds.
function clipEdge(points: readonly number[], axis: number, bound: number, side: number): number[] {
  const out: number[] = [];
  const count = points.length >> 1;
  if (count === 0) return out;
  let px = points[count * 2 - 2];
  let py = points[count * 2 - 1];
  let previousInside = side * ((axis === 0 ? px : py) - bound) >= 0;
  for (let k = 0; k < count; k++) {
    const x = points[k * 2];
    const y = points[k * 2 + 1];
    const inside = side * ((axis === 0 ? x : y) - bound) >= 0;
    if (inside !== previousInside) {
      if (axis === 0) out.push(bound, py + (y - py) * ((bound - px) / (x - px)));
      else out.push(px + (x - px) * ((bound - py) / (y - py)), bound);
    }
    if (inside) out.push(x, y);
    px = x;
    py = y;
    previousInside = inside;
  }
  return out;
}

function composePaintMatrix(out: ShapeCommandToken[], index: number, region: Readonly<Matrix>): void {
  if (index >= out.length) return;
  const token = out[index] as Matrix | null;
  const paint = token !== null && typeof token === 'object' ? token : createMatrix();
  const composed = createMatrix();
  multiplyMatrix(composed, region, paint);
  out[index] = composed;
}

function createScale9PaintRegions(
  mapper: Readonly<Scale9Mapper>,
  x: number,
  y: number,
  width: number,
  height: number,
): Scale9PaintRegion[] {
  const columns = getAxisSpans(x, width, (value) => mapper.mapX(value));
  const rows = getAxisSpans(y, height, (value) => mapper.mapY(value));
  const regions: Scale9PaintRegion[] = [];
  for (const [top, bottom, scaleY, offsetY] of rows) {
    for (const [left, right, scaleX, offsetX] of columns) {
      regions.push({
        left,
        top,
        right,
        bottom,
        transform: createMatrix(scaleX, 0, 0, scaleY, offsetX, offsetY),
      });
    }
  }
  return regions;
}

// The end of the fill group a paint command opens: the next command that changes or ends the fill.
function findFillGroupEnd(
  commands: readonly ShapeCommandToken[],
  start: number,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
): number {
  for (let at = start; at + 1 < commands.length; at = getCommandEnd(commands, at)) {
    const key = commands[at] as string;
    if ((handlers.has(key) && !key.startsWith('line')) || FILL_KEYS.includes(key)) return at;
  }
  return commands.length;
}

function getCommandEnd(commands: readonly ShapeCommandToken[], index: number): number {
  return Math.min(index + 2 + ((commands[index + 1] as number) || 0), commands.length);
}

// Where the box `left`..`right` by `top`..`bottom` lies against the region: OUTSIDE when no point of it
// can reach the region, INSIDE when every point does, CROSSING otherwise. Touching counts as reaching,
// so geometry on a cut is clipped as any other.
function getBoundsPlacement(
  left: number,
  top: number,
  right: number,
  bottom: number,
  region: Readonly<Scale9PaintRegion>,
): number {
  if (right < region.left || left > region.right || bottom < region.top || top > region.bottom) return OUTSIDE;
  if (left >= region.left && right <= region.right && top >= region.top && bottom <= region.bottom) return INSIDE;
  return CROSSING;
}

// Where a flattened contour lies against the region (`getBoundsPlacement`).
function getContourPlacement(contour: readonly number[], region: Readonly<Scale9PaintRegion>): number {
  let left = Infinity;
  let top = Infinity;
  let right = -Infinity;
  let bottom = -Infinity;
  for (let k = 0; k + 1 < contour.length; k += 2) {
    const x = contour[k];
    const y = contour[k + 1];
    if (x < left) left = x;
    if (x > right) right = x;
    if (y < top) top = y;
    if (y > bottom) bottom = y;
  }
  return getBoundsPlacement(left, top, right, bottom, region);
}

// Flattens curves finely enough that the largest region scale keeps them within a tenth of a unit.
function getFlattenTolerance(regions: readonly Scale9PaintRegion[]): number {
  let scale = 1e-9;
  for (const region of regions) {
    scale = Math.max(scale, Math.abs(region.transform.a), Math.abs(region.transform.d));
  }
  return 0.1 / scale;
}

// Where the paint command of a line state starts: a texture line style follows the style it paints.
function getLinePaintStart(line: readonly ShapeCommandToken[]): number {
  const first = getCommandEnd(line, 0);
  return first < line.length ? first : 0;
}

// Splits a path into its subpaths, each opening with a move, with curves kept and every operand,
// control points included, in its bounds, so the curve lies within them. Drawing after a close starts
// a new subpath at the closed one's start, as a renderer continues the pen there.
function getPathSubpaths(path: Readonly<Path>): Scale9Subpath[] {
  const subpaths: Scale9Subpath[] = [];
  const data = path.data;
  let current: Scale9Subpath | null = null;
  let x = 0;
  let y = 0;
  let startX = 0;
  let startY = 0;
  let di = 0;
  for (const verb of path.commands) {
    if (verb === PathCommand.MOVE_TO || verb === PathCommand.WIDE_MOVE_TO) {
      if (verb === PathCommand.WIDE_MOVE_TO) di += 2;
      x = startX = data[di];
      y = startY = data[di + 1];
      di += 2;
      current = null;
      continue;
    }
    if (verb === PathCommand.CLOSE) {
      if (current !== null) current.verbs.push(PathCommand.CLOSE);
      x = startX;
      y = startY;
      current = null;
      continue;
    }
    const count = getPathCommandOperandCount(verb);
    if (count === 0) continue;
    if (current === null) {
      current = {
        verbs: [PathCommand.MOVE_TO],
        data: [x, y],
        left: x,
        top: y,
        right: x,
        bottom: y,
      };
      subpaths.push(current);
      startX = x;
      startY = y;
    }
    const wide = verb === PathCommand.WIDE_LINE_TO;
    current.verbs.push(wide ? PathCommand.LINE_TO : verb);
    for (let k = wide ? 2 : 0; k < count; k += 2) {
      x = data[di + k];
      y = data[di + k + 1];
      current.data.push(x, y);
      if (x < current.left) current.left = x;
      if (x > current.right) current.right = x;
      if (y < current.top) current.top = y;
      if (y > current.bottom) current.bottom = y;
    }
    di += count;
  }
  return subpaths;
}

function pushCommand(out: ShapeCommandToken[], key: string, args: readonly ShapeCommandToken[]): void {
  out.push(key, args.length);
  for (const arg of args) out.push(arg);
}

// Draws a region's whole subpaths and clipped pieces as one path, so the fill rule holds across them.
function pushDrawPath(
  out: ShapeCommandToken[],
  whole: readonly Scale9Subpath[],
  pieces: readonly number[][],
  winding: PathWinding,
): void {
  const verbs: number[] = [];
  const data: number[] = [];
  pushSubpaths(verbs, data, whole);
  for (const piece of pieces) {
    for (let k = 0; k + 1 < piece.length; k += 2) {
      verbs.push(k === 0 ? PathCommand.MOVE_TO : PathCommand.LINE_TO);
      data.push(piece[k], piece[k + 1]);
    }
  }
  pushCommand(out, 'drawPath', [verbs, data, winding]);
}

// Draws a region's whole centreline subpaths and clipped centreline pieces as one path: a trailing NaN
// marks a piece that closes.
function pushStrokePath(out: ShapeCommandToken[], whole: readonly Scale9Subpath[], pieces: readonly number[][]): void {
  const verbs: number[] = [];
  const data: number[] = [];
  pushSubpaths(verbs, data, whole);
  for (const piece of pieces) {
    const closes = Number.isNaN(piece[piece.length - 1]);
    const length = closes ? piece.length - 1 : piece.length;
    for (let k = 0; k + 1 < length; k += 2) {
      verbs.push(k === 0 ? PathCommand.MOVE_TO : PathCommand.LINE_TO);
      data.push(piece[k], piece[k + 1]);
    }
    if (closes) verbs.push(PathCommand.CLOSE);
  }
  pushCommand(out, 'drawPath', [verbs, data, 'nonZero']);
}

function pushSubpaths(verbs: number[], data: number[], subpaths: readonly Scale9Subpath[]): void {
  for (const subpath of subpaths) {
    for (const verb of subpath.verbs) verbs.push(verb);
    for (const value of subpath.data) data.push(value);
  }
}

function pushRange(out: ShapeCommandToken[], source: readonly ShapeCommandToken[], start: number, end: number): void {
  for (let k = start; k < end; k++) out.push(source[k]);
}

// Cuts the centreline of each geometry run under a registered line paint at the grid. A fill over the
// run is drawn first, stroke-free, from the same geometry; each region then strokes its pieces under a
// copy of the line state whose paint carries its mapping; the authored fill and line state are restored
// after.
function splitLinePaint(
  out: ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
  regions: readonly Scale9PaintRegion[],
  tolerance: number,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
): void {
  const source = out.slice();
  out.length = 0;
  let line: ShapeCommandToken[] | null = null;
  let fill: ShapeCommandToken[] | null = null;
  const pen = { x: 0, y: 0 };
  let index = 0;
  while (index + 1 < source.length) {
    const key = source[index] as string;
    const end = getCommandEnd(source, index);
    const paintAt = line === null ? 0 : getLinePaintStart(line);
    const handler = line === null ? undefined : handlers.get(line[paintAt] as string);
    if (handler === undefined || line === null || !GEOMETRY_KEYS.includes(key)) {
      line = trackLine(line, key, source, index, end);
      if (FILL_KEYS.includes(key)) fill = key === 'endFill' ? null : source.slice(index, end);
      trackPen(pen, key, source, index);
      pushRange(out, source, index, end);
      index = end;
      continue;
    }
    let runEnd = index;
    while (runEnd + 1 < source.length && GEOMETRY_KEYS.includes(source[runEnd] as string)) {
      runEnd = getCommandEnd(source, runEnd);
    }
    const path = createPath();
    path.commands.push(PathCommand.MOVE_TO);
    path.data.push(pen.x, pen.y);
    for (let at = index; at < runEnd; at = getCommandEnd(source, at)) {
      appendShapeGeometryCommand(path, source[at] as string, source, at + 2);
      trackPen(pen, source[at] as string, source, at);
    }
    pushCommand(out, 'endStroke', []);
    if (fill !== null) {
      pushRange(out, source, index, runEnd);
      pushCommand(out, 'endFill', []);
    }
    const paint = line.slice(paintAt);
    if (!isScale9StrokeRefused(paint, regions, handler)) {
      if (paint[11] === 'normal' && isRadialStrokeStretched(paint, regions, handler)) {
        const outline = getRadialStrokeOutline(paint, flattenPath(path, tolerance), mapper);
        for (const region of regions) pushRadialStrokeOutlinePiece(out, paint, outline, region, handler);
      } else {
        const pieces = splitSubpaths(getPathSubpaths(path), regions, true);
        for (let r = 0; r < regions.length; r++) {
          if (pieces.whole[r].length === 0 && pieces.cut[r].length === 0) continue;
          const state = line.slice();
          handler(state, paintAt + 2, regions[r].transform);
          for (const token of state) out.push(token);
          pushStrokePath(out, pieces.whole[r], pieces.cut[r]);
          pushCommand(out, 'endStroke', []);
        }
      }
    }
    for (const token of line) out.push(token);
    if (fill !== null) for (const token of fill) out.push(token);
    pushCommand(out, 'moveTo', [pen.x, pen.y]);
    index = runEnd;
  }
}

// Sorts subpaths into regions. A subpath inside one region is kept whole, curves and all, since that
// region maps it affinely; any other is flattened finely enough for the largest scale among the regions
// it reaches and clipped to each of them: as closed contours for a fill, as open polylines for a stroke
// `centreline`.
function splitSubpaths(
  subpaths: readonly Scale9Subpath[],
  regions: readonly Scale9PaintRegion[],
  centreline: boolean,
): { whole: Scale9Subpath[][]; cut: number[][][] } {
  const whole: Scale9Subpath[][] = [];
  const cut: number[][][] = [];
  for (let r = 0; r < regions.length; r++) {
    whole.push([]);
    cut.push([]);
  }
  for (const subpath of subpaths) {
    const { left, top, right, bottom } = subpath;
    let inside = -1;
    let scale = 1e-9;
    for (let r = 0; r < regions.length && inside === -1; r++) {
      const placement = getBoundsPlacement(left, top, right, bottom, regions[r]);
      if (placement === INSIDE) inside = r;
      if (placement !== OUTSIDE) {
        scale = Math.max(scale, Math.abs(regions[r].transform.a), Math.abs(regions[r].transform.d));
      }
    }
    if (inside !== -1) {
      whole[inside].push(subpath);
      continue;
    }
    const path = createPath();
    path.commands = subpath.verbs;
    path.data = subpath.data;
    const contours = flattenPath(path, 0.1 / scale);
    for (let r = 0; r < regions.length; r++) {
      if (getBoundsPlacement(left, top, right, bottom, regions[r]) === OUTSIDE) continue;
      if (!centreline) {
        for (const piece of clipContours(contours, regions[r])) cut[r].push(piece);
        continue;
      }
      for (const contour of contours) for (const piece of clipPolylines(contour, regions[r])) cut[r].push(piece);
    }
  }
  return { whole, cut };
}

// The line state after the command at `start`: a line style or gradient line style replaces it, and a
// texture line style keeps the thickness and caps of the style before it and replaces only its paint.
function trackLine(
  line: ShapeCommandToken[] | null,
  key: string,
  source: readonly ShapeCommandToken[],
  start: number,
  end: number,
): ShapeCommandToken[] | null {
  if (key === 'lineStyle' || key === 'lineGradientStyle') return source.slice(start, end);
  if (key === 'lineTextureStyle') {
    const state = line === null || line[0] === 'lineTextureStyle' ? [] : line.slice(0, getCommandEnd(line, 0));
    for (let k = start; k < end; k++) state.push(source[k]);
    return state;
  }
  return key === 'endStroke' ? null : line;
}

function trackPen(
  pen: { x: number; y: number },
  key: string,
  source: readonly ShapeCommandToken[],
  index: number,
): void {
  writeShapeGeometryCommandEnd(pen, pen.x, pen.y, key, source, index + 2);
}

// Where a contour lies against a region (getContourPlacement).
const OUTSIDE = 0;
const INSIDE = 1;
const CROSSING = 2;

// The commands that end a fill group.
const FILL_KEYS: readonly string[] = ['beginFill', 'beginGradientFill', 'beginTextureFill', 'endFill'];

// The commands that draw geometry a stroke follows.
const GEOMETRY_KEYS: readonly string[] = [
  'cubicCurveTo',
  'drawCircle',
  'drawEllipse',
  'drawPath',
  'drawRectangle',
  'drawRoundedRectangle',
  'lineTo',
  'moveTo',
  'quadraticCurveTo',
];

const LINE_KEYS: readonly string[] = ['lineStyle', 'lineGradientStyle', 'lineTextureStyle', 'endStroke'];

// The built-in paint commands that need a handler to be mapped.
const SCALE9_SHAPE_PAINT_KEYS: readonly string[] = [
  'beginGradientFill',
  'beginTextureFill',
  'lineGradientStyle',
  'lineTextureStyle',
];
