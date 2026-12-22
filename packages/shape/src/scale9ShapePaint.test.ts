import type { Matrix } from '@flighthq/geometry/contract';
import { createMatrix, inverseMatrix } from '@flighthq/geometry/contract';

import type { Scale9Mapper, ShapeCommandToken } from './contract.shape-types.ts';
import { createShapeScale9MapperFromGrid, mapScale9ShapeCommands } from './scale9ShapeCommands.ts';
import {
  explainScale9ShapePaint,
  mapScale9ShapeGradientFillPaint,
  mapScale9ShapeGradientLinePaint,
  mapScale9ShapeTextureFillPaint,
  mapScale9ShapeTextureLinePaint,
  registerScale9ShapePaintCommand,
  registerScale9ShapePaintCommands,
  splitScale9ShapePaint,
  unregisterScale9ShapePaintCommand,
} from './scale9ShapePaint.ts';

afterEach(() => {
  for (const key of [...PAINT_KEYS, 'vendorFill']) unregisterScale9ShapePaintCommand(key);
});

describe('explainScale9ShapePaint', () => {
  it('names unregistered paint and a missing split', () => {
    expect(explainScale9ShapePaint(gradientPanel(createMatrix()), panelMapper())).toEqual({
      complete: false,
      missingGrid: false,
      missingSplit: true,
      refusedPaintKeys: [],
      unmappedPaintKeys: ['beginGradientFill'],
      unsplitGeometryKeys: [],
    });
  });

  it('is complete once registered and reports a mapper without a grid', () => {
    registerScale9ShapePaintCommands();
    const source = gradientPanel(createMatrix());
    expect(explainScale9ShapePaint(source, panelMapper()).complete).toBe(true);
    const gridless = { ...panelMapper(), grid: undefined };
    const explanation = explainScale9ShapePaint(source, gridless);
    expect(explanation.missingGrid && !explanation.complete).toBe(true);
  });

  it('refuses a stretched radial stroke at any line scale mode but normal', () => {
    registerScale9ShapePaintCommands();
    const paint = createMatrix(0.05, 0, 0, 0.05, 40, 60);
    for (const scaleMode of ['none', 'horizontal', 'vertical']) {
      const explanation = explainScale9ShapePaint(gradientOutline(paint, 'radial', scaleMode), panelMapper());
      expect(explanation.refusedPaintKeys).toEqual(['lineGradientStyle']);
      expect(explanation.complete).toBe(false);
    }
    expect(explainScale9ShapePaint(gradientOutline(paint, 'radial', 'normal'), panelMapper()).complete).toBe(true);
    expect(explainScale9ShapePaint(gradientOutline(paint, 'linear', 'none'), panelMapper()).complete).toBe(true);
    expect(explainScale9ShapePaint(gradientOutline(paint, 'radial', 'none'), unstretchedMapper()).complete).toBe(true);
  });

  it('names geometry under mapped paint the split cannot cut', () => {
    registerScale9ShapePaintCommands();
    const triangles: ShapeCommandToken[] = ['drawTriangles', 4, [0, 0, 100, 0, 0, 100], null, null, 'none'];
    const gradient = gradientPanel(createMatrix());
    gradient.splice(gradient.length - 2, 0, ...triangles, 'vendorShape', 1, 7);
    const explanation = explainScale9ShapePaint(gradient, panelMapper());
    expect(explanation.unsplitGeometryKeys).toEqual(['drawTriangles', 'vendorShape']);
    expect(explanation.complete).toBe(false);
    // Triangles under a texture fill that carry texture coordinates take their paint from them.
    const textured = texturedTriangles([0, 0, 1, 0, 0, 1]);
    expect(explainScale9ShapePaint(textured, panelMapper())).toMatchObject({ complete: true, unsplitGeometryKeys: [] });
    // A mapped stroke over them is still drawn whole.
    const stroked = [...gradientOutline(createMatrix()).slice(0, 15), ...textured];
    expect(explainScale9ShapePaint(stroked, panelMapper()).unsplitGeometryKeys).toEqual(['drawTriangles']);
    // Geometry under solid paint is not reported.
    expect(explainScale9ShapePaint(['beginFill', 1, 0xff, ...triangles], panelMapper()).complete).toBe(true);
  });

  it('ignores solid paint', () => {
    const source: ShapeCommandToken[] = ['beginFill', 1, 0xff, 'lineStyle', 2, 2, 0xff, 'lineTo', 2, 10, 10];
    expect(explainScale9ShapePaint(source, panelMapper()).complete).toBe(true);
  });
});

describe('mapScale9ShapeGradientFillPaint', () => {
  it('composes the region before the gradient matrix', () => {
    const tokens = gradientPanel(createMatrix(2, 0, 0, 3, 5, 7));
    mapScale9ShapeGradientFillPaint(tokens, 2, createMatrix(4, 0, 0, 2, 10, 20));
    const composed = tokens[5] as Matrix;
    expect([composed.a, composed.b, composed.c, composed.d, composed.tx, composed.ty]).toEqual([8, 0, 0, 6, 30, 34]);
  });

  it('treats a missing matrix as the identity', () => {
    const tokens = gradientPanel(createMatrix());
    tokens.splice(5, 1, null);
    mapScale9ShapeGradientFillPaint(tokens, 2, createMatrix(4, 0, 0, 2, 10, 20));
    const composed = tokens[5] as Matrix;
    expect([composed.a, composed.d, composed.tx, composed.ty]).toEqual([4, 2, 10, 20]);
  });
});

describe('mapScale9ShapeGradientLinePaint', () => {
  it('composes the region into the gradient stroke matrix after the thickness', () => {
    const tokens = gradientOutline(createMatrix(2, 0, 0, 3, 5, 7)).slice(0, 15);
    mapScale9ShapeGradientLinePaint(tokens, 2, createMatrix(4, 0, 0, 2, 10, 20));
    const composed = tokens[6] as Matrix;
    expect([composed.a, composed.d, composed.tx, composed.ty]).toEqual([8, 6, 30, 34]);
    expect(tokens[2]).toBe(3);
  });
});

describe('mapScale9ShapeTextureFillPaint', () => {
  it('composes the region into the texture matrix', () => {
    const tokens: ShapeCommandToken[] = ['beginTextureFill', 2, null, createMatrix(1, 0, 0, 1, 3, 0)];
    mapScale9ShapeTextureFillPaint(tokens, 2, createMatrix(4, 0, 0, 1, -60, 0));
    const composed = tokens[3] as Matrix;
    expect([composed.a, composed.tx]).toEqual([4, -48]);
  });
});

describe('mapScale9ShapeTextureLinePaint', () => {
  it('composes the region into the texture stroke matrix', () => {
    const tokens: ShapeCommandToken[] = ['lineTextureStyle', 2, null, createMatrix(1, 0, 0, 1, 3, 0)];
    mapScale9ShapeTextureLinePaint(tokens, 2, createMatrix(4, 0, 0, 1, -60, 0));
    const composed = tokens[3] as Matrix;
    expect([composed.a, composed.tx]).toEqual([4, -48]);
  });
});

describe('registerScale9ShapePaintCommand', () => {
  it('runs a caller handler for its own paint key', () => {
    registerScale9ShapePaintCommand('vendorFill', (out, at, region) => {
      out[at] = region.a;
    });
    const source: ShapeCommandToken[] = ['vendorFill', 1, 0, 'drawRectangle', 4, 0, 0, 100, 100, 'endFill', 0];
    const out = map(source);
    const scales = commandsOf(out)
      .filter(([key]) => key === 'vendorFill')
      .map(([, at]) => out[at] as number);
    expect(scales).toHaveLength(9);
    expect(scales).toContain(1);
    expect(scales.some((scale) => scale > 1)).toBe(true);
  });
});

describe('registerScale9ShapePaintCommands', () => {
  it('registers gradient and texture fills and strokes', () => {
    registerScale9ShapePaintCommands();
    const source: ShapeCommandToken[] = [
      'beginGradientFill',
      0,
      'beginTextureFill',
      0,
      'lineGradientStyle',
      0,
      'lineTextureStyle',
      0,
    ];
    expect(explainScale9ShapePaint(source, panelMapper()).complete).toBe(true);
  });

  it('splits a gradient fill into nine regions whose paint matches the natural layout', () => {
    registerScale9ShapePaintCommands();
    const paint = createMatrix(0.05, 0.02, -0.01, 0.04, 50, 40);
    const mapper = panelMapper();
    const out = map(gradientPanel(paint));
    const commands = commandsOf(out);
    expect(commands.filter(([key]) => key === 'beginGradientFill')).toHaveLength(9);
    for (let k = 0; k + 1 < commands.length; k++) {
      const [key, paintAt] = commands[k];
      if (key !== 'beginGradientFill') continue;
      const [next, pathAt] = commands[k + 1];
      expect(next).toBe('drawPath');
      const regionPaint = out[paintAt + 3] as Matrix;
      const data = out[pathAt + 1] as number[];
      for (let p = 0; p + 1 < data.length; p += 2) {
        const natural = paintSpace(paint, unmap(mapper.mapX, data[p]), unmap(mapper.mapY, data[p + 1]));
        const sliced = paintSpace(regionPaint, data[p], data[p + 1]);
        expect(sliced[0]).toBeCloseTo(natural[0], 6);
        expect(sliced[1]).toBeCloseTo(natural[1], 6);
      }
    }
  });

  it('covers the whole sliced panel', () => {
    registerScale9ShapePaintCommands();
    const out = map(gradientPanel(createMatrix()));
    let area = 0;
    for (const [key, at] of commandsOf(out)) {
      if (key !== 'drawPath') continue;
      const data = out[at + 1] as number[];
      for (let p = 0; p + 1 < data.length; p += 2) {
        const next = (p + 2) % data.length;
        area += data[p] * data[next + 1] - data[next] * data[p + 1];
      }
    }
    expect(Math.abs(area) / 2).toBeCloseTo(400 * 200, 6);
  });

  it('maps a solid fill identically with or without paint handlers', () => {
    const source: ShapeCommandToken[] = [
      'beginFill',
      1,
      0xff0000ff,
      'drawRectangle',
      4,
      0,
      0,
      100,
      100,
      'endFill',
      0,
      'lineStyle',
      2,
      2,
      0xff,
      'moveTo',
      2,
      10,
      10,
      'lineTo',
      2,
      90,
      90,
    ];
    const plain = map(source);
    registerScale9ShapePaintCommands();
    expect(map(source)).toEqual(plain);
  });

  it('strokes the unsplit geometry after the pieces', () => {
    registerScale9ShapePaintCommands();
    const source: ShapeCommandToken[] = ['lineStyle', 2, 2, 0xff, ...gradientPanel(createMatrix())];
    const keys = commandsOf(map(source)).map(([key]) => key);
    expect(keys.filter((key) => key === 'drawPath')).toHaveLength(9);
    expect(keys[1]).toBe('endStroke');
    expect(keys.slice(-4)).toEqual(['lineStyle', 'moveTo', 'drawRectangle', 'endFill']);
    expect(keys.slice(2, keys.lastIndexOf('lineStyle'))).not.toContain('lineStyle');
  });

  it('cuts a gradient stroke at the grid into the regions its outline crosses', () => {
    registerScale9ShapePaintCommands();
    const paint = createMatrix(0.05, 0.02, -0.01, 0.04, 50, 40);
    const mapper = panelMapper();
    const out = map(gradientOutline(paint));
    const commands = commandsOf(out);
    const strokes = commands.filter(([key]) => key === 'lineGradientStyle');
    // The authored style, eight region copies (the outline never enters the centre), and the restore.
    expect(strokes).toHaveLength(10);
    for (let k = 0; k + 1 < commands.length; k++) {
      const [key, paintAt] = commands[k];
      const [next, pathAt] = commands[k + 1];
      if (key !== 'lineGradientStyle' || next !== 'drawPath') continue;
      expect(out[paintAt]).toBe(3);
      const regionPaint = out[paintAt + 4] as Matrix;
      const data = out[pathAt + 1] as number[];
      for (let p = 0; p + 1 < data.length; p += 2) {
        const natural = paintSpace(paint, unmap(mapper.mapX, data[p]), unmap(mapper.mapY, data[p + 1]));
        const sliced = paintSpace(regionPaint, data[p], data[p + 1]);
        expect(sliced[0]).toBeCloseTo(natural[0], 6);
        expect(sliced[1]).toBeCloseTo(natural[1], 6);
      }
    }
  });

  it('fills a radial stroke outline region by region when the region paint stretches unevenly', () => {
    registerScale9ShapePaintCommands();
    const paint = createMatrix(0.05, 0, 0, 0.05, 40, 60);
    const mapper = panelMapper();
    const out = map(gradientOutline(paint, 'radial'));
    const commands = commandsOf(out);
    // Only the authored style and its restore remain strokes; the eight border regions fill instead, and
    // the centre, inside the ring's hole, draws nothing.
    expect(commands.filter(([key]) => key === 'lineGradientStyle')).toHaveLength(2);
    expect(commands.filter(([key]) => key === 'beginGradientFill')).toHaveLength(8);
    for (let k = 0; k + 1 < commands.length; k++) {
      const [key, paintAt] = commands[k];
      const [next, pathAt] = commands[k + 1];
      if (key !== 'beginGradientFill' || next !== 'drawPath') continue;
      expect(out[paintAt]).toBe('radial');
      const regionPaint = out[paintAt + 3] as Matrix;
      const data = out[pathAt + 1] as number[];
      for (let p = 0; p + 1 < data.length; p += 2) {
        // Every outline point lies within half the thickness of the laid-out 400 by 200 rectangle.
        const edge = Math.min(
          Math.abs(data[p]),
          Math.abs(data[p] - 400),
          Math.abs(data[p + 1]),
          Math.abs(data[p + 1] - 200),
        );
        // A clipped point may also sit on a cut, where the region ends.
        const onCut = [20, 380].includes(data[p]) || [20, 180].includes(data[p + 1]);
        if (!onCut) expect(edge).toBeLessThanOrEqual(1.5 + 1e-9);
        const natural = paintSpace(paint, unmap(mapper.mapX, data[p]), unmap(mapper.mapY, data[p + 1]));
        const sliced = paintSpace(regionPaint, data[p], data[p + 1]);
        expect(sliced[0]).toBeCloseTo(natural[0], 6);
        expect(sliced[1]).toBeCloseTo(natural[1], 6);
      }
    }
  });

  it('keeps the authored corner at a closed outline start as a join', () => {
    registerScale9ShapePaintCommands();
    const out = map(gradientOutline(createMatrix()));
    const commands = commandsOf(out);
    const first = commands.findIndex(([key, at]) => key === 'drawPath' && (out[at + 1] as number[])[0] === 0);
    const verbs = out[commands[first][1]] as number[];
    const data = out[commands[first][1] + 1] as number[];
    expect(verbs).toEqual([1, 2, 2]);
    expect(data).toEqual([0, 20, 0, 0, 20, 0]);
  });

  it('fills whole under a gradient stroke and strokes the pieces after', () => {
    registerScale9ShapePaintCommands();
    const source: ShapeCommandToken[] = ['beginFill', 1, 0xffffffff, ...gradientOutline(createMatrix()), 'endFill', 0];
    const keys = commandsOf(map(source)).map(([key]) => key);
    const rectangle = keys.indexOf('drawRectangle');
    expect(keys.slice(rectangle - 1, rectangle + 2)).toEqual(['endStroke', 'drawRectangle', 'endFill']);
    expect(keys.filter((key) => key === 'drawRectangle')).toHaveLength(1);
    expect(keys.slice(-4)).toEqual(['lineGradientStyle', 'beginFill', 'moveTo', 'endFill']);
  });

  it('leaves a refused radial stroke out and still fills under it', () => {
    registerScale9ShapePaintCommands();
    const outline = gradientOutline(createMatrix(0.05, 0, 0, 0.05, 40, 60), 'radial', 'none');
    const keys = commandsOf(map(['beginFill', 1, 0xffffffff, ...outline, 'endFill', 0])).map(([key]) => key);
    // The authored style and its restore remain; no region strokes or fills the refused stroke.
    expect(keys.filter((key) => key === 'lineGradientStyle')).toHaveLength(2);
    expect(keys).not.toContain('beginGradientFill');
    expect(keys).not.toContain('drawPath');
    const rectangle = keys.indexOf('drawRectangle');
    expect(keys.slice(rectangle - 1, rectangle + 2)).toEqual(['endStroke', 'drawRectangle', 'endFill']);
  });

  it('strokes a radial gradient under a layout that does not stretch it', () => {
    registerScale9ShapePaintCommands();
    const mapper = unstretchedMapper();
    const out: ShapeCommandToken[] = [];
    mapScale9ShapeCommands(out, gradientOutline(createMatrix(0.05, 0, 0, 0.05, 40, 60), 'radial'), mapper);
    const keys = commandsOf(out).map(([key]) => key);
    expect(keys).not.toContain('beginGradientFill');
    expect(keys.filter((key) => key === 'lineGradientStyle')).toHaveLength(10);
  });

  it('restores the whole line state when a texture line style paints a line style', () => {
    registerScale9ShapePaintCommands();
    const lineStyle: ShapeCommandToken[] = ['lineStyle', 7, 4, 0xff, false, 'normal', 'none', 'round', 3];
    const texture: ShapeCommandToken[] = ['lineTextureStyle', 2, TEXTURE, createMatrix()];
    const source: ShapeCommandToken[] = [...lineStyle, ...texture, ...gradientPanel(createMatrix())];
    source.push('drawRectangle', 4, 10, 10, 30, 30);
    const out = map(source);
    const keys = commandsOf(out).map(([key]) => key);
    // Every texture line style the mapped stream carries, region strokes and restores alike, follows the
    // line style that gives it its thickness.
    const textures = keys.flatMap((key, k) => (key === 'lineTextureStyle' ? [k] : []));
    expect(textures.length).toBeGreaterThan(2);
    for (const k of textures) expect(keys[k - 1]).toBe('lineStyle');
    for (const [key, at] of commandsOf(out)) if (key === 'lineStyle') expect(out[at]).toBe(4);
  });

  it('keeps triangles in a fill group whole under the authored paint', () => {
    registerScale9ShapePaintCommands();
    const paint = createMatrix(2, 0, 0, 2, 5, 5);
    const source = texturedTriangles([0, 0, 1, 0, 0, 1], paint);
    const out = map(source);
    const commands = commandsOf(out);
    const keys = commands.map(([key]) => key);
    expect(keys).toEqual(['beginTextureFill', 'drawTriangles', 'endFill', 'moveTo', 'endFill']);
    expect(out[commands[0][1] + 1]).toBe(paint);
    // The registered vertex rule is not installed here, so the vertices pass through as recorded.
    expect(out[commands[1][1]]).toEqual([0, 0, 100, 0, 0, 100]);
  });

  it('keeps a path fill rule through the split', () => {
    registerScale9ShapePaintCommands();
    const source = gradientPanel(createMatrix());
    source.splice(9, 6, 'drawPath', 3, [1, 2, 2, 2], [0, 0, 100, 0, 100, 100, 0, 100], 'evenOdd');
    const out = map(source);
    const paths = commandsOf(out).filter(([key]) => key === 'drawPath');
    expect(paths).toHaveLength(9);
    for (const [, at] of paths) expect(out[at + 2]).toBe('evenOdd');
  });

  it('keeps a curve inside one region whole and flattens only what a cut crosses', () => {
    registerScale9ShapePaintCommands();
    const source = gradientPanel(createMatrix());
    source.splice(9, 6, 'drawCircle', 3, 10, 10, 5, 'drawCircle', 3, 50, 10, 5);
    const out = map(source);
    const paths = commandsOf(out).filter(([key]) => key === 'drawPath');
    // The corner circle stays four cubics in the top-left region; the edge circle, inside the top edge
    // region, also stays whole there.
    expect(paths).toHaveLength(2);
    for (const [, at] of paths) expect((out[at] as number[]).filter((verb) => verb === 6)).toHaveLength(4);
  });

  it('leaves paint whole for a gridless mapper', () => {
    registerScale9ShapePaintCommands();
    const out: ShapeCommandToken[] = [];
    mapScale9ShapeCommands(out, gradientPanel(createMatrix()), { ...panelMapper(), grid: undefined });
    expect(commandsOf(out).map(([key]) => key)).toEqual(['beginGradientFill', 'drawRectangle', 'endFill']);
  });
});

describe('splitScale9ShapePaint', () => {
  it('keeps the stream in source coordinates and continues the pen', () => {
    const handlers = new Map([['beginGradientFill', mapScale9ShapeGradientFillPaint]]);
    const out: ShapeCommandToken[] = [
      ...gradientPanel(createMatrix()).slice(0, 9),
      'moveTo',
      2,
      10,
      10,
      'lineTo',
      2,
      90,
      10,
      'lineTo',
      2,
      90,
      90,
    ];
    splitScale9ShapePaint(out, panelMapper(), handlers);
    const commands = commandsOf(out);
    const [last, at] = commands[commands.length - 1];
    expect(last).toBe('moveTo');
    expect([out[at], out[at + 1]]).toEqual([90, 90]);
    for (const [key, pathAt] of commands) {
      if (key !== 'drawPath') continue;
      for (const value of out[pathAt + 1] as number[]) {
        expect(value).toBeGreaterThanOrEqual(10);
        expect(value).toBeLessThanOrEqual(90);
      }
    }
  });
});

describe('unregisterScale9ShapePaintCommand', () => {
  it('removes the split with the last handler', () => {
    registerScale9ShapePaintCommands();
    unregisterScale9ShapePaintCommand('beginGradientFill');
    const source = gradientPanel(createMatrix());
    expect(commandsOf(map(source))).toHaveLength(3);
    const explanation = explainScale9ShapePaint(source, panelMapper());
    expect(explanation.unmappedPaintKeys).toEqual(['beginGradientFill']);
    expect(explanation.missingSplit).toBe(false);
    for (const key of PAINT_KEYS) unregisterScale9ShapePaintCommand(key);
    expect(explainScale9ShapePaint(source, panelMapper()).missingSplit).toBe(true);
  });
});

function commandsOf(tokens: readonly ShapeCommandToken[]): [string, number][] {
  const out: [string, number][] = [];
  for (let index = 0; index + 1 < tokens.length; index += 2 + (tokens[index + 1] as number)) {
    out.push([tokens[index] as string, index + 2]);
  }
  return out;
}

function gradientOutline(paint: Matrix, type = 'linear', scaleMode = 'normal'): ShapeCommandToken[] {
  return [
    'lineGradientStyle',
    13,
    3,
    type,
    [0x000000ff, 0xffffffff],
    [0, 255],
    paint,
    'pad',
    'rgb',
    0,
    false,
    scaleMode,
    'none',
    'miter',
    3,
    'drawRectangle',
    4,
    0,
    0,
    100,
    100,
  ];
}

function gradientPanel(paint: Matrix): ShapeCommandToken[] {
  return [
    'beginGradientFill',
    7,
    'linear',
    [0x000000ff, 0xffffffff],
    [0, 255],
    paint,
    'pad',
    'rgb',
    0,
    'drawRectangle',
    4,
    0,
    0,
    100,
    100,
    'endFill',
    0,
  ];
}

function map(source: readonly ShapeCommandToken[]): ShapeCommandToken[] {
  const out: ShapeCommandToken[] = [];
  mapScale9ShapeCommands(out, source, panelMapper());
  return out;
}

function paintSpace(paint: Readonly<Matrix>, x: number, y: number): number[] {
  const inverse = createMatrix();
  inverseMatrix(inverse, paint);
  return [inverse.a * x + inverse.c * y + inverse.tx, inverse.b * x + inverse.d * y + inverse.ty];
}

// A 100 by 100 panel with a 20-unit border, laid out four times wider and twice as tall.
function panelMapper(): Scale9Mapper {
  return createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: 100, height: 100 },
    { x: 20, y: 20, width: 60, height: 60 },
    4,
    2,
  )!;
}

function texturedTriangles(uvs: number[] | null, paint: Matrix = createMatrix()): ShapeCommandToken[] {
  return [
    'beginTextureFill',
    2,
    TEXTURE,
    paint,
    'drawTriangles',
    4,
    [0, 0, 100, 0, 0, 100],
    null,
    uvs,
    'none',
    'endFill',
    0,
  ];
}

// The same panel laid out at its natural size, so no region stretches.
function unstretchedMapper(): Scale9Mapper {
  return createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: 100, height: 100 },
    { x: 20, y: 20, width: 60, height: 60 },
    1,
    1,
  )!;
}

// The source coordinate a monotonic mapper sends to `value`.
function unmap(map: (value: number) => number, value: number): number {
  let low = -1000;
  let high = 1000;
  for (let k = 0; k < 200; k++) {
    const middle = (low + high) / 2;
    if (map(middle) < value) low = middle;
    else high = middle;
  }
  return (low + high) / 2;
}

// A stand-in texture: the split never reads it, only carries it.
const TEXTURE = { id: 1 } as never;

const PAINT_KEYS = ['beginGradientFill', 'beginTextureFill', 'lineGradientStyle', 'lineTextureStyle'];
