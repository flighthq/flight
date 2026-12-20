import { createRectangle } from '@flighthq/geometry/contract';
import { PathCommand } from '@flighthq/path/contract';

import { registerDefaultShapeBoundsCommands } from './registerDefaultShapeBoundsCommands.ts';
import { createShape } from './shape.ts';
import {
  computeShapeBoundsRectangle,
  defaultShapeBoundsCubicCurveTo,
  defaultShapeBoundsDrawCircle,
  defaultShapeBoundsDrawEllipse,
  defaultShapeBoundsDrawPath,
  defaultShapeBoundsDrawRectangle,
  defaultShapeBoundsDrawRoundedRectangle,
  defaultShapeBoundsEndStroke,
  defaultShapeBoundsExpandPointPairs,
  defaultShapeBoundsFlush,
  defaultShapeBoundsLineGradientStyle,
  defaultShapeBoundsLineStyle,
  defaultShapeBoundsLineTo,
  defaultShapeBoundsMoveTo,
  defaultShapeBoundsQuadraticCurveTo,
  explainShapeBounds,
  normalizeShapeStrokeMiterLimit,
  normalizeShapeStrokeWidth,
  setShapeBoundsGuard,
} from './shapeBounds.ts';
import { getShapeBoundsCommand, registerShapeBoundsCommand } from './shapeBoundsRegistry.ts';
import {
  appendShapeBeginFill,
  appendShapeCubicCurveTo,
  appendShapeEllipse,
  appendShapeEllipticalArcTo,
  appendShapeEndStroke,
  appendShapeLineGradientStyle,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapePath,
  appendShapeRoundedRectangle,
  appendShapeRectangle,
  appendShapeTangentArcTo,
} from './shapeCommands.ts';

beforeAll(() => {
  registerDefaultShapeBoundsCommands();
});

describe('computeShapeBoundsRectangle', () => {
  it('returns false for an unknown command without inventing geometry', () => {
    const shape = ((created) => {
      Object.assign(created.data, { commands: ['__test.missing__', 2, 1, 2] });
      return created;
    })(createShape());
    const out = createRectangle(10, 20, 30, 40);

    expect(computeShapeBoundsRectangle(out, shape)).toBe(false);
    expect(out).toMatchObject({ height: 0, width: 0, x: 0, y: 0 });
  });

  it('keeps known contributions while reporting an incomplete stream', () => {
    const shape = createShape();
    appendShapeRectangle(shape, 10, 20, 30, 40);
    shape.data.commands.push('__test.missing-after-known__', 0);
    const out = createRectangle();

    expect(computeShapeBoundsRectangle(out, shape)).toBe(false);
    expect(out).toMatchObject({ height: 40, width: 30, x: 10, y: 20 });
  });

  it('selects fill-only or ink-inclusive contributions from the same command binding', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 10, 0x000000ff);
    appendShapeRectangle(shape, 0, 0, 100, 50);
    const fill = createRectangle();
    const ink = createRectangle();

    expect(computeShapeBoundsRectangle(fill, shape, 'fill')).toBe(true);
    expect(computeShapeBoundsRectangle(ink, shape, 'ink')).toBe(true);

    expect(fill).toMatchObject({ height: 50, width: 100, x: 0, y: 0 });
    expect(ink).toMatchObject({ height: 60, width: 110, x: -5, y: -5 });
  });

  it('resolves a miter from adjacent segment summaries', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 30, 0x000000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 6,
    });
    appendShapeMoveTo(shape, -110, -110);
    appendShapeLineTo(shape, 0, 0);
    appendShapeLineTo(shape, 110, -110);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape);

    expect(out.y + out.height).toBeGreaterThan(18);
  });

  it('falls back to the half-width bevel envelope beyond the authored miter limit', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 30, 0x000000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 1,
    });
    appendShapeMoveTo(shape, -110, -110);
    appendShapeLineTo(shape, 0, 0);
    appendShapeLineTo(shape, 110, -110);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape);

    expect(out.y + out.height).toBeCloseTo(15);
  });

  it('includes square cap extension for an open stroke', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 10, 0x000000ff, { pixelHinting: false, scaleMode: 'normal', caps: 'square' });
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 100, 0);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape);

    expect(out).toMatchObject({ height: 10, width: 110, x: -5, y: -5 });
  });

  it('tracks CLOSE as the final segment and last-to-first join', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 10, 0x000000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    appendShapePath(
      shape,
      [PathCommand.MOVE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.CLOSE],
      [0, 0, 100, 0, 50, 100],
    );
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape);

    expect(out.x).toBeLessThan(0);
    expect(out.y + out.height).toBeGreaterThan(100);
  });

  it('uses the correct axes for cubic extrema', () => {
    const shape = createShape();
    appendShapeMoveTo(shape, 0, 0);
    appendShapeCubicCurveTo(shape, 0, 0, 200, 150, 200, 0);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape, 'fill');

    expect(out).toMatchObject({ width: 200, x: 0, y: 0 });
    expect(out.height).toBeCloseTo(200 / 3, 5);
  });

  it('uses center and radii semantics for ellipse bounds', () => {
    const shape = createShape();
    appendShapeEllipse(shape, 100, 100, 60, 30);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape, 'fill');

    expect(out).toMatchObject({ height: 60, width: 120, x: 40, y: 70 });
  });

  it('includes endpoint elliptical arcs and tangent arcs', () => {
    const elliptical = createShape();
    appendShapeMoveTo(elliptical, 0, 0);
    appendShapeEllipticalArcTo(elliptical, 50, 25, 0, false, true, 100, 0);
    const ellipticalBounds = createRectangle();
    computeShapeBoundsRectangle(ellipticalBounds, elliptical, 'fill');
    expect(ellipticalBounds).toMatchObject({ height: 25, width: 100, x: 0, y: -25 });

    const tangent = createShape();
    appendShapeMoveTo(tangent, 0, 0);
    appendShapeTangentArcTo(tangent, 100, 0, 100, 100, 20);
    const tangentBounds = createRectangle();
    computeShapeBoundsRectangle(tangentBounds, tangent, 'fill');
    expect(tangentBounds).toMatchObject({ width: 100, x: 0, y: 0 });
    expect(tangentBounds.height).toBeCloseTo(20);
  });

  it('keeps rounded rectangle bounds equal to its authored rectangle', () => {
    const shape = createShape();
    appendShapeRoundedRectangle(shape, 10, 20, 100, 50, 24);
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape, 'fill');

    expect(out).toMatchObject({ height: 50, width: 100, x: 10, y: 20 });
  });

  it('passes only the registered command arguments through the reusable cursor', () => {
    const key = '__test.cursor__';
    const seen: unknown[] = [];
    registerShapeBoundsCommand({
      fillBounds: (context, command) => {
        seen.push(command.length, command.getArgument(-1), command.getArgument(0), command.getArgument(2));
        context.expandPoint(command.getArgument(0) as number, command.getArgument(1) as number);
      },
      key: key as never,
      strokeBounds: null,
    });
    const shape = ((created) => {
      Object.assign(created.data, { commands: [key, 2, 7, 9, 'drawRectangle', 4, 0, 0, 1, 1] });
      return created;
    })(createShape());
    const out = createRectangle();

    computeShapeBoundsRectangle(out, shape, 'fill');

    expect(seen).toEqual([2, undefined, 7, undefined]);
    expect(out).toMatchObject({ height: 9, width: 7, x: 0, y: 0 });
  });
});

describe('defaultShapeBoundsCubicCurveTo', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsCubicCurveTo).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsDrawCircle', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsDrawCircle).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsDrawEllipse', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsDrawEllipse).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsDrawPath', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsDrawPath).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsDrawRectangle', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsDrawRectangle).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsDrawRoundedRectangle', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsDrawRoundedRectangle).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsEndStroke', () => {
  it('keeps earlier ink but leaves later geometry unstroked', () => {
    expect(getShapeBoundsCommand('endStroke')?.strokeBounds).toBe(defaultShapeBoundsEndStroke);
    const shape = createShape();
    appendShapeLineStyle(shape, 10, 0x112233ff);
    appendShapeRectangle(shape, 0, 0, 20, 20);
    appendShapeEndStroke(shape);
    appendShapeRectangle(shape, 40, 0, 20, 20);
    const ink = createRectangle();
    expect(computeShapeBoundsRectangle(ink, shape, 'ink')).toBe(true);
    expect(ink).toMatchObject({ x: -5, y: -5, width: 65, height: 30 });
  });
});

describe('defaultShapeBoundsExpandPointPairs', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsExpandPointPairs).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsFlush', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsFlush).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsLineGradientStyle', () => {
  it('uses the gradient stroke width without a preceding solid style', () => {
    expect(getShapeBoundsCommand('lineGradientStyle')?.strokeBounds).toBe(defaultShapeBoundsLineGradientStyle);
    const shape = createShape();
    appendShapeLineGradientStyle(shape, 6, 'linear', [0xff000080, 0x0000ffff], [0, 255]);
    appendShapeRectangle(shape, 0, 0, 20, 20);
    const ink = createRectangle();
    expect(computeShapeBoundsRectangle(ink, shape, 'ink')).toBe(true);
    expect(ink).toMatchObject({ x: -3, y: -3, width: 26, height: 26 });
  });
});

describe('defaultShapeBoundsLineStyle', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsLineStyle).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsLineTo', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsLineTo).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsMoveTo', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsMoveTo).toBeTypeOf('function');
  });
});

describe('defaultShapeBoundsQuadraticCurveTo', () => {
  it('is available for paired command registration', () => {
    expect(defaultShapeBoundsQuadraticCurveTo).toBeTypeOf('function');
  });
});

describe('explainShapeBounds', () => {
  it('reports each missing key once without diagnostic prose in the core traversal', () => {
    const shape = ((created) => {
      Object.assign(created.data, { commands: ['__test.a__', 0, '__test.b__', 0, '__test.a__', 0] });
      return created;
    })(createShape());

    expect(explainShapeBounds(shape, 'fill')).toEqual({
      complete: false,
      missingCommandKeys: ['__test.a__', '__test.b__'],
      mode: 'fill',
    });
  });
});

describe('normalizeShapeStrokeMiterLimit', () => {
  it('uses Canvas default 10 for nonpositive or nonfinite values', () => {
    expect(normalizeShapeStrokeMiterLimit(0)).toBe(10);
    expect(normalizeShapeStrokeMiterLimit(-2)).toBe(10);
    expect(normalizeShapeStrokeMiterLimit(Infinity)).toBe(10);
    expect(normalizeShapeStrokeMiterLimit(Number.NaN)).toBe(10);
    expect(normalizeShapeStrokeMiterLimit(3)).toBe(3);
  });
});

describe('normalizeShapeStrokeWidth', () => {
  it('uses Canvas default 1 for nonpositive and nonfinite widths', () => {
    expect(normalizeShapeStrokeWidth(0)).toBe(1);
    expect(normalizeShapeStrokeWidth(-2)).toBe(1);
    expect(normalizeShapeStrokeWidth(Infinity)).toBe(1);
    expect(normalizeShapeStrokeWidth(Number.NaN)).toBe(1);
    expect(normalizeShapeStrokeWidth(3)).toBe(3);
  });
});

describe('setShapeBoundsGuard', () => {
  afterEach(() => setShapeBoundsGuard(null));

  it('exposes missing commands to a separately installed diagnostic policy', () => {
    const misses: string[] = [];
    setShapeBoundsGuard((_shape, _mode, key) => misses.push(key));

    computeShapeBoundsRectangle(
      createRectangle(),
      ((created) => {
        Object.assign(created.data, { commands: ['__test.guard-callback__', 0] });
        return created;
      })(createShape()),
    );

    expect(misses).toEqual(['__test.guard-callback__']);
  });
});
