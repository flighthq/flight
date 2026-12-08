import { createMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { getTextureViewSize } from '@flighthq/texture/contract';
import type { Texture } from '@flighthq/texture/contract';

import type {
  Scale9Mapper,
  ShapeBoundsCommand,
  ShapeBoundsCommandHandler,
  ShapeCommandToken,
  TriangleCulling,
} from './contract.shape-types.ts';
import { registerScale9ShapeCommand } from './scale9ShapeCommands.ts';
import { registerShapeBoundsCommand } from './shapeBoundsRegistry.ts';

// The opt-in read path for the condensed `drawTriangles` command. The command stays stored as recorded;
// nothing in the standard pipeline reads it. A caller that wants triangles drawn registers this module's
// pieces with the registries every reader already consults: `registerShapeDrawTriangles` covers bounds
// and nine-slice, the canvas command `canvasDrawTriangles` covers Canvas and, through the shape
// rasterizer, DOM, GL and WebGPU, and `registerShapeDrawTrianglesHitTest` covers precise hit testing.
// The GPU mesh lane never tessellates triangles: `hasNonSolidShapeFill` routes any shape carrying them
// to the rasterizer.
//
// Reading expands the entry into ordinary commands. Each surviving triangle is a DISTINCT fill in draw
// order — the active fill opened again, then a closed three-point path — so overlapping triangles
// composite one over another (alpha accumulates) and opposite windings never cancel. A textured
// triangle (UV data under an active texture fill) opens a texture fill of the same texture whose matrix
// maps its UVs affinely onto its corners; the third component of uvt triples is ignored, so there is no
// perspective correction. The caller's fill is opened again after the list, so later drawing paints as
// it would have.
//
// A triangle is dropped when it has no area, a non-finite corner, or an index that is not an integer
// naming a vertex; a trailing partial triple is ignored. `positive` culling drops triangles whose signed
// area in y-down local space is positive (clockwise as drawn) and `negative` drops the rest.
//
// Separate fills are what make overlap and winding exact, and they have two visible costs: each
// triangle is antialiased on its own, so edges shared by adjacent triangles can show hairline cracks
// where the coverage of the two sides does not sum to one, and an active line style strokes every
// triangle, so shared edges are stroked twice. A dense or per-frame mesh draws faster, and seamlessly,
// as a quad batch, a 2D mesh, or through the renderer's custom-draw bracket.

// Appends the ordinary commands one condensed `drawTriangles` entry reads as. `argumentIndex` is the
// entry's first argument (the vertices) in `commands`; the fill active there is read from the commands
// before it.
export function expandShapeDrawTriangles(
  out: ShapeCommandToken[],
  commands: readonly ShapeCommandToken[],
  argumentIndex: number,
): void {
  const fillAt = findActiveShapeFill(commands, argumentIndex - 2);
  const fill: readonly ShapeCommandToken[] = fillAt === -1 ? [] : getShapeCommandTokens(commands, fillAt);
  const texture = fill[0] === 'beginTextureFill' ? (fill[2] as Texture) : null;
  forEachShapeDrawTriangle(commands, argumentIndex, texture, (x0, y0, x1, y1, x2, y2, matrix) => {
    if (matrix !== null) out.push('beginTextureFill', 2, texture, matrix);
    else for (let k = 0; k < fill.length; k++) out.push(fill[k]);
    out.push('moveTo', 2, x0, y0, 'lineTo', 2, x1, y1, 'lineTo', 2, x2, y2, 'lineTo', 2, x0, y0);
  });
  if (fill.length > 0) for (let k = 0; k < fill.length; k++) out.push(fill[k]);
}

// Rewrites every condensed `drawTriangles` entry in `source` into the ordinary commands it reads as,
// writing the stream to `out`; `out` may be `source`. For readers that take a whole stream, such as
// fill-region resolution behind a precise hit test.
export function expandShapeDrawTrianglesCommands(out: ShapeCommandToken[], source: readonly ShapeCommandToken[]): void {
  const expanded: ShapeCommandToken[] = out === (source as unknown[]) ? [] : out;
  if (expanded === out) out.length = 0;
  let i = 0;
  while (i < source.length) {
    const end = i + 2 + (source[i + 1] as number);
    if (source[i] === 'drawTriangles') expandShapeDrawTriangles(expanded, source, i + 2);
    else for (let k = i; k < end; k++) expanded.push(source[k]);
    i = end;
  }
  if (expanded !== out) {
    out.length = expanded.length;
    for (let k = 0; k < expanded.length; k++) out[k] = expanded[k];
  }
}

// Remaps a condensed `drawTriangles` entry's vertices through a nine-slice mapper; indices and UVs keep
// their values, since they name corners and texture positions rather than local points.
export function mapScale9ShapeDrawTriangles(
  out: ShapeCommandToken[],
  argumentIndex: number,
  mapper: Readonly<Scale9Mapper>,
): void {
  const vertices = out[argumentIndex] as readonly number[];
  const mapped: number[] = new Array<number>(vertices.length);
  for (let k = 0; k + 1 < vertices.length; k += 2) {
    mapped[k] = mapper.mapX(vertices[k]);
    mapped[k + 1] = mapper.mapY(vertices[k + 1]);
  }
  if (vertices.length % 2 === 1) mapped[vertices.length - 1] = vertices[vertices.length - 1];
  out[argumentIndex] = mapped;
}

// Registers the triangle read path with the backend-neutral registries: bounds, and nine-slice
// remapping. Renderers draw triangles once their canvas command set carries `canvasDrawTriangles`.
export function registerShapeDrawTriangles(): void {
  registerShapeBoundsCommand(shapeDrawTrianglesBoundsCommand);
  registerScale9ShapeCommand('drawTriangles', mapScale9ShapeDrawTriangles);
}

// Calls `visit` for each surviving triangle of the entry whose first argument is at `argumentIndex`,
// with its corners in clockwise order and, when `texture` is given and the entry carries UVs, the
// matrix mapping its UVs onto those corners. A textured triangle whose UVs or texture view have no area
// is skipped.
function forEachShapeDrawTriangle(
  commands: readonly ShapeCommandToken[],
  argumentIndex: number,
  texture: Texture | null,
  visit: (x0: number, y0: number, x1: number, y1: number, x2: number, y2: number, matrix: Matrix | null) => void,
): void {
  const vertices = commands[argumentIndex] as readonly number[];
  const indices = commands[argumentIndex + 1] as readonly number[] | null;
  const uvtData = commands[argumentIndex + 2] as readonly number[] | null;
  const culling = commands[argumentIndex + 3] as TriangleCulling;
  const vertexCount = Math.floor(vertices.length / 2);
  const triangleCount = Math.floor((indices === null ? vertexCount : indices.length) / 3);
  const textured = texture !== null && uvtData !== null;
  const uvStride = uvtData !== null && vertexCount > 0 && uvtData.length >= vertexCount * 3 ? 3 : 2;
  if (textured) getTextureViewSize(_viewSize, texture);

  for (let t = 0; t < triangleCount; t++) {
    const i0 = indices === null ? t * 3 : indices[t * 3];
    let i1 = indices === null ? t * 3 + 1 : indices[t * 3 + 1];
    let i2 = indices === null ? t * 3 + 2 : indices[t * 3 + 2];
    if (!isVertexIndex(i0, vertexCount) || !isVertexIndex(i1, vertexCount) || !isVertexIndex(i2, vertexCount)) {
      continue;
    }
    const area =
      (vertices[i1 * 2] - vertices[i0 * 2]) * (vertices[i2 * 2 + 1] - vertices[i0 * 2 + 1]) -
      (vertices[i2 * 2] - vertices[i0 * 2]) * (vertices[i1 * 2 + 1] - vertices[i0 * 2 + 1]);
    // A non-finite corner makes the area non-finite, so it is dropped with the flat triangles.
    if (area === 0 || !Number.isFinite(area)) continue;
    if ((culling === 'positive' && area > 0) || (culling === 'negative' && area < 0)) continue;
    if (area < 0) {
      const swap = i1;
      i1 = i2;
      i2 = swap;
    }
    let matrix: Matrix | null = null;
    if (textured) {
      matrix = solveTriangleTextureMatrix(vertices, uvtData, uvStride, i0, i1, i2);
      if (matrix === null) continue;
    }
    visit(
      vertices[i0 * 2],
      vertices[i0 * 2 + 1],
      vertices[i1 * 2],
      vertices[i1 * 2 + 1],
      vertices[i2 * 2],
      vertices[i2 * 2 + 1],
      matrix,
    );
  }
}

// The position of the fill command active at `before` (a solid, gradient or texture fill), or -1 when
// none is, because no fill was opened or the last one was ended.
function findActiveShapeFill(commands: readonly ShapeCommandToken[], before: number): number {
  let at = -1;
  let i = 0;
  while (i < before) {
    const key = commands[i];
    if (key === 'beginFill' || key === 'beginGradientFill' || key === 'beginTextureFill') at = i;
    else if (key === 'endFill') at = -1;
    i += 2 + (commands[i + 1] as number);
  }
  return at;
}

function getShapeCommandTokens(commands: readonly ShapeCommandToken[], at: number): readonly ShapeCommandToken[] {
  return commands.slice(at, at + 2 + (commands[at + 1] as number));
}

function isVertexIndex(index: number, vertexCount: number): boolean {
  return Number.isInteger(index) && index >= 0 && index < vertexCount;
}

// The affine matrix taking each corner's texture-view pixel `(u * width, v * height)` to the corner, or
// null when those three pixels have no area; solved from the two edge vectors out of the first corner.
function solveTriangleTextureMatrix(
  vertices: readonly number[],
  uvtData: readonly number[],
  uvStride: number,
  i0: number,
  i1: number,
  i2: number,
): Matrix | null {
  const px = uvtData[i0 * uvStride] * _viewSize.x;
  const py = uvtData[i0 * uvStride + 1] * _viewSize.y;
  const p1x = uvtData[i1 * uvStride] * _viewSize.x - px;
  const p1y = uvtData[i1 * uvStride + 1] * _viewSize.y - py;
  const p2x = uvtData[i2 * uvStride] * _viewSize.x - px;
  const p2y = uvtData[i2 * uvStride + 1] * _viewSize.y - py;
  const det = p1x * p2y - p2x * p1y;
  if (det === 0 || !Number.isFinite(det)) return null;

  const qx = vertices[i0 * 2];
  const qy = vertices[i0 * 2 + 1];
  const q1x = vertices[i1 * 2] - qx;
  const q1y = vertices[i1 * 2 + 1] - qy;
  const q2x = vertices[i2 * 2] - qx;
  const q2y = vertices[i2 * 2 + 1] - qy;
  const a = (q1x * p2y - q2x * p1y) / det;
  const c = (q2x * p1x - q1x * p2x) / det;
  const b = (q1y * p2y - q2y * p1y) / det;
  const d = (q2y * p1x - q1y * p2x) / det;
  // Adding zero folds a negative zero into zero, so an exact mapping reads as the plain matrix it is.
  return createMatrix(a + 0, b + 0, c + 0, d + 0, qx - (a * px + c * py) + 0, qy - (b * px + d * py) + 0);
}

// The triangle read path's bounds contribution in both modes: each surviving triangle traced as its own
// closed path.
export const shapeBoundsDrawTriangles: ShapeBoundsCommandHandler = (context, command) => {
  const args: ShapeCommandToken[] = ['drawTriangles', 4];
  for (let k = 0; k < 4; k++) args.push(command.getArgument(k) ?? null);
  forEachShapeDrawTriangle(args, 2, null, (x0, y0, x1, y1, x2, y2) => {
    context.moveTo(x0, y0);
    context.lineTo(x1, y1);
    context.lineTo(x2, y2);
    context.closePath();
    context.flushPath();
  });
};

// The bounds contribution of the triangle read path: the surviving triangles' outlines.
export const shapeDrawTrianglesBoundsCommand: ShapeBoundsCommand<'drawTriangles'> = {
  fillBounds: shapeBoundsDrawTriangles,
  key: 'drawTriangles',
  strokeBounds: shapeBoundsDrawTriangles,
};

const _viewSize = { x: 0, y: 0 };
