import { createMatrix, createRectangle } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { createTexture } from '@flighthq/texture/contract';
import type { Texture, TextureSource } from '@flighthq/texture/contract';

import type { ShapeCommandToken, TriangleCulling } from './contract.shape-types.ts';
import { registerDefaultShapeBoundsCommands } from './registerDefaultShapeBoundsCommands.ts';
import { mapScale9ShapeCommands, unregisterScale9ShapeCommand } from './scale9ShapeCommands.ts';
import { createShape } from './shape.ts';
import { computeShapeBoundsRectangle } from './shapeBounds.ts';
import { clearShapeBoundsCommands, getShapeBoundsCommand } from './shapeBoundsRegistry.ts';
import { appendShapeBeginFill, appendShapeDrawTriangles, appendShapeLineStyle } from './shapeCommands.ts';
import {
  expandShapeDrawTriangles,
  expandShapeDrawTrianglesCommands,
  mapScale9ShapeDrawTriangles,
  registerShapeDrawTriangles,
  shapeBoundsDrawTriangles,
  shapeDrawTrianglesBoundsCommand,
} from './shapeDrawTriangles.ts';
import { getShapeFillRegions } from './shapeFill.ts';

// Clockwise (positive signed area in y-down local space) and its counter-clockwise mirror.
const CLOCKWISE = [0, 0, 10, 0, 0, 10];
const COUNTER_CLOCKWISE = [0, 0, 0, 10, 10, 0];
const RED: ShapeCommandToken[] = ['beginFill', 1, 0xff000080];

// A 100x50 texture, so a normalized UV of (1, 1) is texture pixel (100, 50).
function sizedTexture(): Texture {
  return createTexture({ dimension: '2d', source: { height: 50, width: 100 } as TextureSource });
}

function triangles(
  vertices: number[],
  indices: number[] | null = null,
  uvtData: number[] | null = null,
  culling: TriangleCulling = 'none',
): ShapeCommandToken[] {
  return ['drawTriangles', 4, vertices, indices, uvtData, culling];
}

// The closed three-point path one surviving triangle reads as.
function path(x0: number, y0: number, x1: number, y1: number, x2: number, y2: number): ShapeCommandToken[] {
  return ['moveTo', 2, x0, y0, 'lineTo', 2, x1, y1, 'lineTo', 2, x2, y2, 'lineTo', 2, x0, y0];
}

function expand(stream: readonly ShapeCommandToken[]): ShapeCommandToken[] {
  const out: ShapeCommandToken[] = [];
  expandShapeDrawTrianglesCommands(out, stream);
  return out;
}

function transformPoint(matrix: Readonly<Matrix>, x: number, y: number): [number, number] {
  return [matrix.a * x + matrix.c * y + matrix.tx, matrix.b * x + matrix.d * y + matrix.ty];
}

afterEach(() => {
  clearShapeBoundsCommands();
  unregisterScale9ShapeCommand('drawTriangles');
});

describe('expandShapeDrawTriangles', () => {
  it('opens the active fill again for each triangle, then once more for what follows', () => {
    const stream = [...RED, ...triangles([...CLOCKWISE, 20, 0, 30, 0, 20, 10])];
    const out: ShapeCommandToken[] = [];
    expandShapeDrawTriangles(out, stream, RED.length + 2);
    expect(out).toEqual([...RED, ...path(0, 0, 10, 0, 0, 10), ...RED, ...path(20, 0, 30, 0, 20, 10), ...RED]);
  });

  it('reads index triples and ignores a trailing partial triple', () => {
    const out: ShapeCommandToken[] = [];
    const stream = [...RED, ...triangles([0, 0, 10, 0, 10, 10, 0, 10], [0, 1, 2, 0, 2, 3, 1])];
    expandShapeDrawTriangles(out, stream, RED.length + 2);
    expect(out).toEqual([...RED, ...path(0, 0, 10, 0, 10, 10), ...RED, ...path(0, 0, 10, 10, 0, 10), ...RED]);
  });

  it('draws bare paths and restores nothing when no fill is active', () => {
    const out: ShapeCommandToken[] = [];
    expandShapeDrawTriangles(out, ['endFill', 0, ...triangles(CLOCKWISE)], 4);
    expect(out).toEqual(path(0, 0, 10, 0, 0, 10));
  });
});

describe('expandShapeDrawTrianglesCommands', () => {
  it('ignores a trailing partial triple of unindexed vertices', () => {
    expect(expand([...RED, ...triangles([...CLOCKWISE, 5, 5])])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
  });

  it('keeps overlapping and opposite-winding triangles as separate clockwise fills', () => {
    // Separate fills composite over each other, so alpha accumulates where they overlap and opposite
    // windings never cancel into a hole the way one nonzero path would.
    expect(expand([...RED, ...triangles([...CLOCKWISE, ...COUNTER_CLOCKWISE])])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
  });

  it('culls clockwise triangles for positive and counter-clockwise ones for negative', () => {
    const both = [...CLOCKWISE, ...COUNTER_CLOCKWISE];
    expect(expand([...RED, ...triangles(both, null, null, 'positive')])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
    expect(expand([...RED, ...triangles(both, null, null, 'negative')])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
    expect(expand([...RED, ...triangles(CLOCKWISE, null, null, 'positive')])).toEqual([...RED, ...RED]);
    expect(expand([...RED, ...triangles(COUNTER_CLOCKWISE, null, null, 'negative')])).toEqual([...RED, ...RED]);
    expect(expand([...RED, ...triangles(CLOCKWISE, [0, 2, 1], null, 'positive')])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
  });

  it('drops zero-area, non-finite and out-of-range triangles', () => {
    const vertices = [0, 0, 5, 5, 10, 10, 0, 10, NaN, 0];
    // Collinear, repeated corner, NaN corner, index past the end, negative index, fractional index.
    const indices = [0, 1, 2, 0, 0, 3, 0, 3, 4, 0, 3, 9, -1, 0, 3, 0, 3, 1.5];
    expect(expand([...RED, ...triangles(vertices, indices)])).toEqual([...RED, ...RED]);
  });

  it('leaves a following rectangle on the caller fill', () => {
    const out = expand([...RED, ...triangles(CLOCKWISE), 'drawRectangle', 4, 20, 20, 5, 5, 'endFill', 0]);
    expect(out).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
      'drawRectangle',
      4,
      20,
      20,
      5,
      5,
      'endFill',
      0,
    ]);
  });

  it('copies a gradient fill for each triangle', () => {
    const gradient: ShapeCommandToken[] = [
      'beginGradientFill',
      8,
      'linear',
      [0xff, 0xffff],
      [1, 1],
      [0, 255],
      null,
      'pad',
      'rgb',
      0,
    ];
    expect(expand([...gradient, ...triangles(CLOCKWISE)])).toEqual([
      ...gradient,
      ...gradient,
      ...path(0, 0, 10, 0, 0, 10),
      ...gradient,
    ]);
  });

  it('maps each textured triangle with a texture fill carrying its UVs onto its corners, then restores the caller fill', () => {
    const texture = sizedTexture();
    const original = createMatrix(2, 0, 0, 2, 5, 5);
    const fill: ShapeCommandToken[] = ['beginTextureFill', 2, texture, original];
    const out = expand([...fill, ...triangles([10, 20, 60, 20, 10, 45], null, [0, 0, 1, 0, 0, 1])]);
    expect(out.slice(0, 4)).toEqual(fill);
    expect(out.slice(4, 7)).toEqual(['beginTextureFill', 2, texture]);
    const matrix = out[7] as Matrix;
    expect(transformPoint(matrix, 0, 0)).toEqual([10, 20]);
    expect(transformPoint(matrix, 100, 0)).toEqual([60, 20]);
    expect(transformPoint(matrix, 0, 50)).toEqual([10, 45]);
    expect(out.slice(8)).toEqual([...path(10, 20, 60, 20, 10, 45), ...fill]);
  });

  it('matches an ordinary texture fill with the same matrix, including UV triples and reordered corners', () => {
    const texture = sizedTexture();
    const fill: ShapeCommandToken[] = ['beginTextureFill', 2, texture, null];
    // UV (0.5, 0.5) of a 100x50 texture spans 50x25 texture pixels onto a 50x25 triangle: the identity.
    const ordinary = [
      ...fill,
      'beginTextureFill',
      2,
      texture,
      createMatrix(1, 0, 0, 1, 0, 0),
      ...path(0, 0, 50, 0, 0, 25),
      ...fill,
    ];
    expect(expand([...fill, ...triangles([0, 0, 50, 0, 0, 25], null, [0, 0, 0.5, 0, 0, 0.5])])).toEqual(ordinary);
    expect(expand([...fill, ...triangles([0, 0, 50, 0, 0, 25], null, [0, 0, 9, 0.5, 0, 9, 0, 0.5, 9])])).toEqual(
      ordinary,
    );
    expect(expand([...fill, ...triangles([0, 0, 0, 25, 50, 0], null, [0, 0, 0, 0.5, 0.5, 0])])).toEqual(ordinary);
  });

  it('drops textured triangles whose UVs or texture view have no area', () => {
    const texture = sizedTexture();
    const fill: ShapeCommandToken[] = ['beginTextureFill', 2, texture, null];
    expect(expand([...fill, ...triangles(CLOCKWISE, null, [0, 0, 0.5, 0.5, 1, 1])])).toEqual([...fill, ...fill]);
    const unbound: ShapeCommandToken[] = ['beginTextureFill', 2, createTexture({ dimension: '2d' }), null];
    expect(expand([...unbound, ...triangles(CLOCKWISE, null, [0, 0, 1, 0, 0, 1])])).toEqual([...unbound, ...unbound]);
  });

  it('fills with the active fill when UVs come without a texture fill', () => {
    expect(expand([...RED, ...triangles(CLOCKWISE, null, [0, 0, 1, 0, 0, 1])])).toEqual([
      ...RED,
      ...RED,
      ...path(0, 0, 10, 0, 0, 10),
      ...RED,
    ]);
  });

  it('may expand in place', () => {
    const stream = [...RED, ...triangles(CLOCKWISE)];
    expandShapeDrawTrianglesCommands(stream, stream);
    expect(stream).toEqual([...RED, ...RED, ...path(0, 0, 10, 0, 0, 10), ...RED]);
  });

  it('hands fill-region resolution one region per triangle', () => {
    const condensed = [...RED, ...triangles([...CLOCKWISE, ...COUNTER_CLOCKWISE])];
    expect(getShapeFillRegions(condensed)).toBeNull();
    const regions = getShapeFillRegions(expand(condensed));
    expect(regions).toHaveLength(2);
    expect(regions!.map((region) => region.color)).toEqual([0xff000080, 0xff000080]);
  });
});

describe('mapScale9ShapeDrawTriangles', () => {
  it('remaps vertices and keeps indices and UVs', () => {
    const indices = [0, 1, 2];
    const uvs = [0, 0, 1, 0, 0, 1];
    const out = triangles([1, 2, 3, 4, 5, 6], indices, uvs);
    mapScale9ShapeDrawTriangles(out, 2, { mapX: (x) => x * 10, mapY: (y) => y + 1 });
    expect(out).toEqual(triangles([10, 3, 30, 5, 50, 7], indices, uvs));
  });
});

describe('registerShapeDrawTriangles', () => {
  it('registers the triangle bounds and the nine-slice remap', () => {
    registerShapeDrawTriangles();
    expect(getShapeBoundsCommand('drawTriangles')).toBe(shapeDrawTrianglesBoundsCommand);
    const out = triangles([1, 1, 2, 1, 1, 2]);
    mapScale9ShapeCommands(out, out, { mapX: (x) => x * 2, mapY: (y) => y * 2 });
    expect(out[2]).toEqual([2, 2, 4, 2, 2, 4]);
  });
});

describe('shapeBoundsDrawTriangles', () => {
  it('traces each surviving triangle as its own closed path', () => {
    const calls: string[] = [];
    const context = {
      closePath: () => calls.push('close'),
      flushPath: () => calls.push('flush'),
      lineTo: (x: number, y: number) => calls.push(`line ${x},${y}`),
      moveTo: (x: number, y: number) => calls.push(`move ${x},${y}`),
    } as never;
    const args = [[...CLOCKWISE, ...COUNTER_CLOCKWISE], null, null, 'positive'];
    shapeBoundsDrawTriangles(context, { getArgument: (k: number) => args[k] as ShapeCommandToken, length: 4 });
    expect(calls).toEqual(['move 0,0', 'line 10,0', 'line 0,10', 'close', 'flush']);
  });
});

describe('shapeDrawTrianglesBoundsCommand', () => {
  it('bounds the surviving triangles, so culled ones add nothing', () => {
    registerDefaultShapeBoundsCommands();
    registerShapeDrawTriangles();
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeDrawTriangles(shape, [0, 0, 10, 0, 0, 10, 50, 50, 50, 60, 60, 50], null, null, 'negative');
    const bounds = createRectangle();
    expect(computeShapeBoundsRectangle(bounds, shape, 'fill')).toBe(true);
    expect([bounds.x, bounds.y, bounds.width, bounds.height]).toEqual([0, 0, 10, 10]);
  });

  it('expands stroke bounds around each triangle outline', () => {
    registerDefaultShapeBoundsCommands();
    registerShapeDrawTriangles();
    const shape = createShape();
    appendShapeLineStyle(shape, 4, 0x000000ff);
    appendShapeDrawTriangles(shape, [0, 0, 10, 0, 0, 10]);
    const bounds = createRectangle();
    computeShapeBoundsRectangle(bounds, shape, 'ink');
    expect(bounds.x).toBeLessThan(0);
    expect(bounds.x + bounds.width).toBeGreaterThan(10);
  });
});
