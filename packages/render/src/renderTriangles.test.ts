import { describe, expect, it } from 'vitest';

import {
  compactRenderTriangleIndices,
  getRenderTrianglesDrawIndexCount,
  resolveRenderTriangleCullFace,
} from './renderTriangles.ts';
import type { RenderTrianglesLike } from './types.ts';

function triangles(indices: number[], vertexCount: number): RenderTrianglesLike {
  return {
    colors: null,
    culling: 'none',
    indexCount: indices.length,
    indices: new Uint32Array(indices),
    positions: new Float32Array(vertexCount * 2),
    uvs: new Float32Array(vertexCount * 3),
    vertexCount,
  };
}

describe('compactRenderTriangleIndices', () => {
  it('keeps whole in-range triangles in order and drops the rest', () => {
    const out = new Uint32Array(11);
    const written = compactRenderTriangleIndices(out, triangles([0, 1, 2, 0, 9, 2, 2, 1, 0, 1, 2], 3));
    expect(written).toBe(6);
    expect(Array.from(out.subarray(0, written))).toEqual([0, 1, 2, 2, 1, 0]);
  });

  it('writes nothing for an empty stream', () => {
    expect(compactRenderTriangleIndices(new Uint32Array(0), triangles([], 0))).toBe(0);
  });
});

describe('getRenderTrianglesDrawIndexCount', () => {
  it('rounds down to whole triangles when every index is in range', () => {
    expect(getRenderTrianglesDrawIndexCount(triangles([0, 1, 2, 0, 1], 3))).toBe(3);
  });

  it('reports -1 when a drawn index is out of range', () => {
    expect(getRenderTrianglesDrawIndexCount(triangles([0, 1, 3], 3))).toBe(-1);
  });

  it('ignores indices past the last whole triangle', () => {
    expect(getRenderTrianglesDrawIndexCount(triangles([0, 1, 2, 7], 3))).toBe(3);
  });

  it('reads only indexCount entries', () => {
    const value = triangles([0, 1, 2, 9, 9, 9], 3);
    value.indexCount = 3;
    expect(getRenderTrianglesDrawIndexCount(value)).toBe(3);
  });
});

describe('resolveRenderTriangleCullFace', () => {
  it('culls nothing for none or a degenerate transform', () => {
    expect(resolveRenderTriangleCullFace('none', 1)).toBe('none');
    expect(resolveRenderTriangleCullFace('positive', 0)).toBe('none');
  });

  it('maps local winding through the transform orientation', () => {
    expect(resolveRenderTriangleCullFace('positive', 1)).toBe('front');
    expect(resolveRenderTriangleCullFace('positive', -1)).toBe('back');
    expect(resolveRenderTriangleCullFace('negative', 1)).toBe('back');
    expect(resolveRenderTriangleCullFace('negative', -1)).toBe('front');
  });
});
