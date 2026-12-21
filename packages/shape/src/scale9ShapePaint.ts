import type { Matrix } from '@flighthq/geometry/contract';
import { createMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import type { PathWinding } from '@flighthq/path/contract';
import { createPath, flattenPath, PathCommand } from '@flighthq/path/contract';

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
import { appendShapeGeometryCommand } from './shapeFill.ts';

// Nine-slice paint mapping: a nine-sliced shape looks as if drawn at its natural size, cut into nine
// regions by the grid and each region scaled on its own, paint included. Geometry under a gradient or
// texture fill is split at the grid and each piece carries its region's paint transform. Opt in with
// `registerScale9ShapePaintCommands`; without it the mapper reaches none of this module.

// Why paint in `commands` would be left unmapped by `mapScale9ShapeCommands` under `mapper`. Solid
// fills and strokes never need mapping and are not reported.
export function explainScale9ShapePaint(
  commands: readonly ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
): Scale9ShapePaintExplanation {
  const handlers = getScale9ShapePaintCommands();
  const unmappedPaintKeys: string[] = [];
  let hasPaint = false;
  let index = 0;
  while (index + 1 < commands.length) {
    const key = commands[index] as string;
    const registered = handlers.has(key);
    if (registered || SCALE9_SHAPE_PAINT_KEYS.includes(key)) {
      hasPaint = true;
      if (!registered && !unmappedPaintKeys.includes(key)) unmappedPaintKeys.push(key);
    }
    index += 2 + (commands[index + 1] as number);
  }
  const missingGrid = hasPaint && (mapper.grid ?? null) === null;
  const missingSplit = hasPaint && !hasScale9ShapePaintSplit();
  return {
    complete: unmappedPaintKeys.length === 0 && !missingGrid && !missingSplit,
    missingGrid,
    missingSplit,
    unmappedPaintKeys,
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

// Composes a region's transform into a `beginTextureFill`'s matrix; a missing matrix is the identity.
export function mapScale9ShapeTextureFillPaint(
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

// Registers every built-in paint handler: gradient and texture fills.
export function registerScale9ShapePaintCommands(): void {
  registerScale9ShapePaintCommand('beginGradientFill', mapScale9ShapeGradientFillPaint);
  registerScale9ShapePaintCommand('beginTextureFill', mapScale9ShapeTextureFillPaint);
}

// Splits geometry under each registered fill paint at `mapper`'s grid: every non-empty region draws
// its clipped piece under a copy of the paint whose transform carries the region's mapping. A stroke
// over that geometry is drawn afterwards from the unsplit geometry, so the cuts are never stroked. A
// solid fill is left whole.
export function splitScale9ShapePaint(
  out: ShapeCommandToken[],
  mapper: Readonly<Scale9Mapper>,
  handlers: ReadonlyMap<string, Scale9ShapePaintRemap>,
): void {
  const grid = mapper.grid ?? null;
  if (grid === null) return;
  const regions = createScale9PaintRegions(mapper, grid.x, grid.y, grid.width, grid.height);
  const tolerance = getFlattenTolerance(regions);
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
    for (let at = end; at < groupEnd; at = getCommandEnd(source, at)) {
      const name = source[at] as string;
      appendShapeGeometryCommand(path, name, source, at + 2);
      hasStroke ||= LINE_KEYS.includes(name);
      trackPen(pen, name, source, at);
    }
    const winding: PathWinding = path.winding;
    const contours = flattenPath(path, tolerance);
    if (line !== null) pushCommand(out, 'endStroke', []);
    for (const region of regions) {
      const pieces = clipContours(contours, region);
      if (pieces.length === 0) continue;
      const paint = source.slice(index, end);
      handler(paint, 2, region.transform);
      for (const token of paint) out.push(token);
      pushDrawPath(out, pieces, winding);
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

interface Scale9PaintRegion {
  left: number;
  top: number;
  right: number;
  bottom: number;
  transform: Matrix;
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

function clipContours(contours: readonly number[][], region: Readonly<Scale9PaintRegion>): number[][] {
  const pieces: number[][] = [];
  for (const contour of contours) {
    let points: number[][] = [];
    for (let k = 0; k + 1 < contour.length; k += 2) points.push([contour[k], contour[k + 1]]);
    points = clipEdge(
      points,
      (p) => p[0] >= region.left,
      (a, b) => intersectX(a, b, region.left),
    );
    points = clipEdge(
      points,
      (p) => p[0] <= region.right,
      (a, b) => intersectX(a, b, region.right),
    );
    points = clipEdge(
      points,
      (p) => p[1] >= region.top,
      (a, b) => intersectY(a, b, region.top),
    );
    points = clipEdge(
      points,
      (p) => p[1] <= region.bottom,
      (a, b) => intersectY(a, b, region.bottom),
    );
    if (points.length >= 3) pieces.push(points.flat());
  }
  return pieces;
}

// One Sutherland-Hodgman pass against a half-plane. Clipping a closed contour to a convex region keeps
// the winding number of every point inside it, so either fill rule still holds.
function clipEdge(
  points: readonly number[][],
  inside: (point: readonly number[]) => boolean,
  intersect: (a: readonly number[], b: readonly number[]) => number[],
): number[][] {
  const out: number[][] = [];
  if (points.length === 0) return out;
  let previous = points[points.length - 1];
  for (const point of points) {
    const pointInside = inside(point);
    const previousInside = inside(previous);
    if (pointInside && previousInside) out.push(point);
    else if (pointInside) out.push(intersect(previous, point), point);
    else if (previousInside) out.push(intersect(previous, point));
    previous = point;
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
      regions.push({ left, top, right, bottom, transform: createMatrix(scaleX, 0, 0, scaleY, offsetX, offsetY) });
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

// Flattens curves finely enough that the largest region scale keeps them within a tenth of a unit.
function getFlattenTolerance(regions: readonly Scale9PaintRegion[]): number {
  let scale = 1e-9;
  for (const region of regions) {
    scale = Math.max(scale, Math.abs(region.transform.a), Math.abs(region.transform.d));
  }
  return 0.1 / scale;
}

function intersectX(a: readonly number[], b: readonly number[], x: number): number[] {
  const t = (x - a[0]) / (b[0] - a[0]);
  return [x, a[1] + (b[1] - a[1]) * t];
}

function intersectY(a: readonly number[], b: readonly number[], y: number): number[] {
  const t = (y - a[1]) / (b[1] - a[1]);
  return [a[0] + (b[0] - a[0]) * t, y];
}

function pushCommand(out: ShapeCommandToken[], key: string, args: readonly ShapeCommandToken[]): void {
  out.push(key, args.length);
  for (const arg of args) out.push(arg);
}

function pushDrawPath(out: ShapeCommandToken[], pieces: readonly number[][], winding: PathWinding): void {
  const verbs: number[] = [];
  const data: number[] = [];
  for (const piece of pieces) {
    for (let k = 0; k + 1 < piece.length; k += 2) {
      verbs.push(k === 0 ? PathCommand.MOVE_TO : PathCommand.LINE_TO);
      data.push(piece[k], piece[k + 1]);
    }
  }
  pushCommand(out, 'drawPath', [verbs, data, winding]);
}

function pushRange(out: ShapeCommandToken[], source: readonly ShapeCommandToken[], start: number, end: number): void {
  for (let k = start; k < end; k++) out.push(source[k]);
}

function trackLine(
  line: ShapeCommandToken[] | null,
  key: string,
  source: readonly ShapeCommandToken[],
  start: number,
  end: number,
): ShapeCommandToken[] | null {
  if (key === 'lineStyle' || key === 'lineGradientStyle' || key === 'lineTextureStyle') {
    return source.slice(start, end);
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

// The commands that end a fill group.
const FILL_KEYS: readonly string[] = ['beginFill', 'beginGradientFill', 'beginTextureFill', 'endFill'];

const LINE_KEYS: readonly string[] = ['lineStyle', 'lineGradientStyle', 'lineTextureStyle', 'endStroke'];

// The built-in paint commands that need a handler to be mapped.
const SCALE9_SHAPE_PAINT_KEYS: readonly string[] = [
  'beginGradientFill',
  'beginTextureFill',
  'lineGradientStyle',
  'lineTextureStyle',
];
