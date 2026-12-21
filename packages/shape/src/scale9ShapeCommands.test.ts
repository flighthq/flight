import type { ShapeCommandToken } from './contract.shape-types.ts';
import { createScale9Shape } from './scale9Shape.ts';
import {
  createShapeScale9MapperFromGrid,
  getScale9ShapePaintCommands,
  hasScale9ShapePaintSplit,
  mapScale9ShapeCommands,
  registerScale9ShapeCommand,
  setScale9ShapePaintCommand,
  setScale9ShapePaintGuard,
  setScale9ShapePaintSplit,
  unregisterScale9ShapeCommand,
} from './scale9ShapeCommands.ts';
import { readShapeCommandBuffer, writeShapeCommandBuffer } from './shapeCommandBuffer.ts';
import {
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeEndStroke,
  appendShapeLineStyle,
  appendShapeRectangle,
} from './shapeCommands.ts';
import { getShapeStrokeRegions } from './shapeStroke.ts';

const grid = { x: 10, y: 10, width: 80, height: 80 };

describe('createShapeScale9MapperFromGrid', () => {
  const bounds = { x: 0, y: 0, width: 100, height: 100 };

  it('snapshots both axes and collapses the centre before shrinking the borders', () => {
    const local = { ...grid };
    const mapper = createShapeScale9MapperFromGrid(bounds, local, 2, 0.1)!;
    local.x = 0;
    const points = [0, 5, 10, 50, 90, 95, 100];
    expect(points.map(mapper.mapX)).toEqual([0, 5, 10, 100, 190, 195, 200]);
    expect(points.map(mapper.mapY)).toEqual([0, 2.5, 5, 5, 5, 7.5, 10]);
  });

  it('rejects invalid scales and grids outside the bounds', () => {
    expect(createShapeScale9MapperFromGrid(bounds, grid, 0, 1)).toBeNull();
    expect(createShapeScale9MapperFromGrid(bounds, grid, 1, NaN)).toBeNull();
    expect(createShapeScale9MapperFromGrid(bounds, { ...grid, width: 95 }, 1, 1)).toBeNull();
  });
});

describe('getScale9ShapePaintCommands', () => {
  it('lists the paint handlers set by key', () => {
    const remap = (): void => {};
    setScale9ShapePaintCommand('vendorFill', remap);
    expect(getScale9ShapePaintCommands().get('vendorFill')).toBe(remap);
    setScale9ShapePaintCommand('vendorFill', null);
    expect(getScale9ShapePaintCommands().has('vendorFill')).toBe(false);
  });
});

describe('hasScale9ShapePaintSplit', () => {
  it('reports whether a split strategy is installed', () => {
    expect(hasScale9ShapePaintSplit()).toBe(false);
    setScale9ShapePaintSplit(() => {});
    expect(hasScale9ShapePaintSplit()).toBe(true);
    setScale9ShapePaintSplit(null);
    expect(hasScale9ShapePaintSplit()).toBe(false);
  });
});

describe('mapScale9ShapeCommands', () => {
  const out: ShapeCommandToken[] = [];

  it('preserves packed paint and stroke boundaries through the flat buffer and nine-slice mapping', () => {
    const shape = createScale9Shape(grid);
    appendShapeLineStyle(shape, 3, 0xff000080, { caps: 'round' });
    appendShapeBeginFill(shape, 0x12345678);
    appendShapeRectangle(shape, 1, 2, 3, 4);
    appendShapeEndFill(shape);
    appendShapeRectangle(shape, 10, 20, 30, 40);
    appendShapeEndStroke(shape);
    appendShapeRectangle(shape, 100, 200, 300, 400);
    const source = shape.data.commands;
    const data = new Float64Array(writeShapeCommandBuffer(new Float64Array(0), source));
    expect(writeShapeCommandBuffer(data, source)).toBe(data.length);
    const decoded: ShapeCommandToken[] = [];
    expect(readShapeCommandBuffer(decoded, data)).toBe(true);
    expect(decoded).toEqual(source);
    mapScale9ShapeCommands(out, decoded, { mapX: (x) => x * 2, mapY: (y) => y * 2 });
    expect(out.slice(9, 12)).toEqual(['beginFill', 1, 0x12345678]);
    const regions = getShapeStrokeRegions(out)!;
    expect(regions).toHaveLength(1);
    expect(regions[0].color).toBe(0xff000080);
    expect(regions[0].style.cap).toBe('round');
    expect(Math.max(...regions[0].path.data)).toBe(120);
  });

  it('passes style commands through unchanged', () => {
    const mapper = { mapX: (x: number) => x, mapY: (y: number) => y };
    mapScale9ShapeCommands(out, ['beginFill', 1, 0xff0000ff], mapper);
    expect(out).toEqual(['beginFill', 1, 0xff0000ff]);
  });

  it('remaps moveTo coordinates', () => {
    const mapper = { mapX: (x: number) => x * 2, mapY: (y: number) => y * 3 };
    mapScale9ShapeCommands(out, ['moveTo', 2, 10, 20], mapper);
    expect(out).toEqual(['moveTo', 2, 20, 60]);
  });

  it('remaps lineTo coordinates', () => {
    const mapper = { mapX: (x: number) => x + 5, mapY: (y: number) => y + 10 };
    mapScale9ShapeCommands(out, ['lineTo', 2, 100, 50], mapper);
    expect(out).toEqual(['lineTo', 2, 105, 60]);
  });

  it('remaps drawRectangle corners and recomputes size', () => {
    const mapper = { mapX: (x: number) => x * 2, mapY: (y: number) => y * 2 };
    mapScale9ShapeCommands(out, ['drawRectangle', 4, 10, 20, 50, 30], mapper);
    // x=10Ã¢â€ â€™20, y=20Ã¢â€ â€™40, x+w=60Ã¢â€ â€™120 (w=100), y+h=50Ã¢â€ â€™100 (h=60)
    expect(out).toEqual(['drawRectangle', 4, 20, 40, 100, 60]);
  });

  it('remaps drawRoundedRectangle corners but leaves its radius unchanged', () => {
    const mapper = { mapX: (x: number) => x * 2, mapY: (y: number) => y * 2 };
    mapScale9ShapeCommands(out, ['drawRoundedRectangle', 5, 10, 20, 50, 30, 20], mapper);
    expect(out).toEqual(['drawRoundedRectangle', 5, 20, 40, 100, 60, 20]);
  });

  it('remaps drawCircle center but leaves radius unchanged', () => {
    const mapper = { mapX: (x: number) => x + 5, mapY: (y: number) => y + 10 };
    mapScale9ShapeCommands(out, ['drawCircle', 3, 50, 50, 25], mapper);
    expect(out).toEqual(['drawCircle', 3, 55, 60, 25]);
  });

  it('remaps drawEllipse extrema and recomputes its center and radii', () => {
    const mapper = { mapX: (x: number) => x * 2, mapY: (y: number) => y * 2 };
    mapScale9ShapeCommands(out, ['drawEllipse', 4, 50, 25, 50, 25], mapper);
    expect(out).toEqual(['drawEllipse', 4, 100, 50, 100, 50]);
  });

  it('remaps quadratic and cubic controls plus endpoints', () => {
    const mapper = { mapX: (x: number) => x + 1, mapY: (y: number) => y + 2 };
    mapScale9ShapeCommands(out, ['quadraticCurveTo', 4, 10, 20, 30, 40], mapper);
    expect(out).toEqual(['quadraticCurveTo', 4, 11, 22, 31, 42]);

    mapScale9ShapeCommands(out, ['cubicCurveTo', 6, 1, 2, 3, 4, 5, 6], mapper);
    expect(out).toEqual(['cubicCurveTo', 6, 2, 4, 4, 6, 6, 8]);
  });

  it('keeps separate coordinate data for each drawPath command', () => {
    const mapper = { mapX: (x: number) => x * 10, mapY: (y: number) => y * 100 };
    const source: ShapeCommandToken[] = ['drawPath', 2, [1], [1, 2], 'drawPath', 2, [1], [3, 4]];

    mapScale9ShapeCommands(out, source, mapper);

    expect(out[3]).toEqual([10, 200]);
    expect(out[7]).toEqual([30, 400]);
    expect(out[3]).not.toBe(out[7]);
  });

  it('returns a buffer with the same element count as the input', () => {
    const shape = createScale9Shape(grid);
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeRectangle(shape, 0, 0, 100, 100);
    // A mapper is any pair of coordinate functions; building one from a grid is a renderer's job, and
    // the rewrite under test does not care where the mapping came from.
    mapScale9ShapeCommands(out, shape.data.commands, { mapX: (x) => x * 2, mapY: (y) => y * 2 });
    expect(out).toHaveLength(shape.data.commands.length);
  });
});

describe('registerScale9ShapeCommand', () => {
  afterEach(() => unregisterScale9ShapeCommand('vendor:dot'));

  it('remaps a command outside the built-in vocabulary through the registered rule', () => {
    const out: ShapeCommandToken[] = ['vendor:dot', 2, 3, 4, 'moveTo', 2, 1, 1];
    mapScale9ShapeCommands(out, out, { mapX: (x) => x * 10, mapY: (y) => y * 10 });
    // Unregistered, the command keeps its arguments; the built-in one still maps.
    expect(out).toEqual(['vendor:dot', 2, 3, 4, 'moveTo', 2, 10, 10]);

    registerScale9ShapeCommand('vendor:dot', (commands, at, mapper) => {
      commands[at] = mapper.mapX(commands[at] as number);
      commands[at + 1] = mapper.mapY(commands[at + 1] as number);
    });
    const mapped: ShapeCommandToken[] = ['vendor:dot', 2, 3, 4];
    mapScale9ShapeCommands(mapped, mapped, { mapX: (x) => x * 10, mapY: (y) => y * 10 });
    expect(mapped).toEqual(['vendor:dot', 2, 30, 40]);
  });
});

describe('setScale9ShapePaintCommand', () => {
  it('hands the split its handlers without slicing anything itself', () => {
    const remap = (): void => {};
    let seen: unknown = null;
    setScale9ShapePaintCommand('vendorFill', remap);
    setScale9ShapePaintSplit((_out, _mapper, handlers) => {
      seen = handlers.get('vendorFill');
    });
    mapScale9ShapeCommands([], ['vendorFill', 0], { mapX: (x) => x, mapY: (y) => y });
    setScale9ShapePaintSplit(null);
    setScale9ShapePaintCommand('vendorFill', null);
    expect(seen).toBe(remap);
  });
});

describe('setScale9ShapePaintGuard', () => {
  it('shows the guard each source stream before mapping', () => {
    const source: ShapeCommandToken[] = ['moveTo', 2, 1, 2];
    const seen: (readonly ShapeCommandToken[])[] = [];
    setScale9ShapePaintGuard((stream) => seen.push(stream));
    mapScale9ShapeCommands([], source, { mapX: (x) => x * 2, mapY: (y) => y });
    setScale9ShapePaintGuard(null);
    mapScale9ShapeCommands([], source, { mapX: (x) => x, mapY: (y) => y });
    expect(seen).toEqual([['moveTo', 2, 1, 2]]);
  });
});

describe('setScale9ShapePaintSplit', () => {
  it('runs the split on the copied stream before coordinates are mapped', () => {
    setScale9ShapePaintSplit((out) => {
      out.push('lineTo', 2, 3, 4);
    });
    const out: ShapeCommandToken[] = [];
    mapScale9ShapeCommands(out, ['moveTo', 2, 1, 2], { mapX: (x) => x * 10, mapY: (y) => y });
    setScale9ShapePaintSplit(null);
    expect(out).toEqual(['moveTo', 2, 10, 2, 'lineTo', 2, 30, 4]);
  });
});

describe('unregisterScale9ShapeCommand', () => {
  it('drops the registered rule', () => {
    registerScale9ShapeCommand('vendor:dot', (commands, at) => {
      commands[at] = 0;
    });
    unregisterScale9ShapeCommand('vendor:dot');
    const out: ShapeCommandToken[] = ['vendor:dot', 1, 5];
    mapScale9ShapeCommands(out, out, { mapX: (x) => x, mapY: (y) => y });
    expect(out).toEqual(['vendor:dot', 1, 5]);
  });
});
