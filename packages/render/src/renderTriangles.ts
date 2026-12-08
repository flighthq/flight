import type { RenderTriangleCullFace, RenderTriangleCulling, RenderTrianglesLike } from './types.ts';

/**
 * Writes the indices of every drawable triangle of `triangles` (whole, all three indices below
 * `vertexCount`) into `out` in draw order and returns how many it wrote. `out` must hold at least
 * `indexCount` entries. Backends call it only when `getRenderTrianglesDrawIndexCount` reports that the
 * index stream cannot be drawn as-is.
 */
export function compactRenderTriangleIndices(out: Uint32Array, triangles: Readonly<RenderTrianglesLike>): number {
  const { indices, vertexCount } = triangles;
  const end = triangles.indexCount - (triangles.indexCount % 3);
  let written = 0;
  for (let i = 0; i < end; i += 3) {
    const i0 = indices[i];
    const i1 = indices[i + 1];
    const i2 = indices[i + 2];
    if (i0 >= vertexCount || i1 >= vertexCount || i2 >= vertexCount) continue;
    out[written] = i0;
    out[written + 1] = i1;
    out[written + 2] = i2;
    written += 3;
  }
  return written;
}

/**
 * How many leading indices of `triangles` draw as-is: `indexCount` rounded down to whole triangles when
 * every one of them is below `vertexCount`, or -1 when an out-of-range index means the stream must be
 * compacted with `compactRenderTriangleIndices` first.
 */
export function getRenderTrianglesDrawIndexCount(triangles: Readonly<RenderTrianglesLike>): number {
  const { indices, vertexCount } = triangles;
  const end = triangles.indexCount - (triangles.indexCount % 3);
  for (let i = 0; i < end; i++) {
    if (indices[i] >= vertexCount) return -1;
  }
  return end;
}

/**
 * The face a CCW-front rasterizer must cull so `culling` discards the right local winding, given the
 * determinant of the linear part of the local-to-clip transform. Clip space is y-up, so a clip-space
 * triangle's winding is its local (y-down) winding times the determinant's sign: with a positive
 * determinant locally positive triangles arrive counter-clockwise (front). A zero determinant collapses
 * every triangle, so nothing needs culling.
 */
export function resolveRenderTriangleCullFace(
  culling: RenderTriangleCulling,
  determinant: number,
): RenderTriangleCullFace {
  if (culling === 'none' || determinant === 0) return 'none';
  const positiveIsFront = determinant > 0;
  return (culling === 'positive') === positiveIsFront ? 'front' : 'back';
}
