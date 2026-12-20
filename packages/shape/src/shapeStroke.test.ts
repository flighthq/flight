import { tessellateStrokePath } from '@flighthq/path/contract';
import { PathCommand } from '@flighthq/path/contract';
import { describe, expect, it } from 'vitest';

import type { ShapeCommandToken } from './contract.shape-types.ts';
import { createShape } from './shape.ts';
import {
  appendShapeEllipticalArcTo,
  appendShapeEndStroke,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapePath,
  appendShapePolygon,
  appendShapeRectangle,
  appendShapeTangentArcTo,
} from './shapeCommands.ts';
import { getShapeStrokeRegions, hasNonSolidShapeStroke } from './shapeStroke.ts';

// A 90° corner stroked with the given join, as one span.
function strokedCorner(join: 'bevel' | 'miter' | 'round', thickness = 20) {
  const shape = createShape();
  appendShapeLineStyle(shape, thickness, 0x11223380, {
    pixelHinting: false,
    scaleMode: 'normal',
    caps: 'none',
    joints: join,
    miterLimit: 6,
  });
  appendShapeMoveTo(shape, 0, 0);
  appendShapeLineTo(shape, 100, 0);
  appendShapeLineTo(shape, 100, 100);
  return getShapeStrokeRegions(shape.data.commands);
}

describe('getShapeStrokeRegions', () => {
  it('resolves a solid stroke span into one styled centerline carrying its color + alpha', () => {
    const regions = strokedCorner('miter');
    expect(regions).not.toBeNull();
    expect(regions!.length).toBe(1);
    expect(regions![0].color).toBe(0x11223380);
    expect(regions![0].style).toMatchObject({ width: 20, join: 'miter', cap: 'butt' });
    expect(regions![0].path.commands.length).toBeGreaterThan(0);
    expect(regions![0].path.commands[0]).toBe(PathCommand.MOVE_TO);
  });

  it('converts elliptical and tangent arcs into the stroked centerline', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0x112233ff);
    appendShapeMoveTo(shape, 0, 0);
    appendShapeEllipticalArcTo(shape, 50, 25, 0, false, true, 100, 0);
    appendShapeTangentArcTo(shape, 150, 0, 150, 50, 10);

    const path = getShapeStrokeRegions(shape.data.commands)![0].path;
    expect(path.commands.filter((command) => command === PathCommand.CUBIC_CURVE_TO).length).toBeGreaterThanOrEqual(3);
    expect(path.data.at(-2)).toBeCloseTo(150);
    expect(path.data.at(-1)).toBeCloseTo(10);
  });

  it('carries a tangent arc endpoint across a later stroke-style boundary', () => {
    const shape = createShape();
    appendShapeMoveTo(shape, 0, 0);
    appendShapeTangentArcTo(shape, 100, 0, 100, 100, 20);
    appendShapeLineStyle(shape, 8, 0x112233ff);
    appendShapeLineTo(shape, 100, 50);

    const path = getShapeStrokeRegions(shape.data.commands)![0].path;
    expect(path.data[0]).toBeCloseTo(100);
    expect(path.data[1]).toBeCloseTo(20);
  });

  it('preserves miter, bevel, and round styles for the shared stroke tessellator', () => {
    expect(strokedCorner('miter')![0].style.join).toBe('miter');
    expect(strokedCorner('bevel')![0].style.join).toBe('bevel');
    expect(strokedCorner('round')![0].style.join).toBe('round');
  });

  it('uses the default width for zero until the explicit end command', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 0, 0xff000080);
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 10, 0);
    appendShapeEndStroke(shape);
    appendShapeLineTo(shape, 20, 0);
    const regions = getShapeStrokeRegions(shape.data.commands)!;
    expect(regions).toHaveLength(1);
    expect(regions[0].style.width).toBe(1);
    expect(regions[0].path.data).toEqual([0, 0, 10, 0]);
  });

  it('emits no region for a cleared stroke (endStroke) and for a stroke-free shape', () => {
    const cleared = createShape();
    appendShapeEndStroke(cleared);
    appendShapeMoveTo(cleared, 0, 0);
    appendShapeLineTo(cleared, 50, 0);
    expect(getShapeStrokeRegions(cleared.data.commands)).toEqual([]);

    const strokeFree = createShape();
    appendShapeMoveTo(strokeFree, 0, 0);
    appendShapeLineTo(strokeFree, 50, 0);
    expect(getShapeStrokeRegions(strokeFree.data.commands)).toEqual([]);
  });

  it('closes each span and re-strokes on a new lineStyle (two spans → two regions)', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 10, 0xff0000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 6,
    });
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 50, 0);
    appendShapeLineStyle(shape, 4, 0x00ff00ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'round',
      joints: 'round',
      miterLimit: 6,
    });
    appendShapeMoveTo(shape, 0, 20);
    appendShapeLineTo(shape, 50, 20);
    const regions = getShapeStrokeRegions(shape.data.commands);
    expect(regions!.length).toBe(2);
    expect(regions![0].color).toBe(0xff0000ff);
    expect(regions![1].color).toBe(0x00ff00ff);
  });

  it('tessellates an open styled centerline into a non-empty mesh', () => {
    const region = strokedCorner('miter')![0];
    const mesh = tessellateStrokePath(region.path, region.style);
    expect(mesh).not.toBeNull();
    expect(mesh!.indices.length).toBeGreaterThan(0);
  });

  it('resolves and tessellates a closed rectangle as a hollow ring', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0xff0000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    appendShapeRectangle(shape, 10, 10, 100, 50);
    const region = getShapeStrokeRegions(shape.data.commands)![0];
    expect(tessellateStrokePath(region.path, region.style)).not.toBeNull();
  });

  it('resolves a stroked drawPath carrying a CLOSE verb', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 6, 0x0000ffff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    // A triangle subpath closed by an explicit CLOSE verb — a ring, not an open stroke.
    const verbs = [PathCommand.MOVE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.CLOSE];
    appendShapePath(shape, verbs, [0, 0, 40, 0, 20, 30], 'nonZero');
    const region = getShapeStrokeRegions(shape.data.commands)![0];
    expect(tessellateStrokePath(region.path, region.style)).not.toBeNull();
  });

  it('resolves a stroked return-to-start polygon without a CLOSE verb', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 6, 0x0000ffff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    // appendShapePolygon re-emits the first point as a trailing lineTo (return-to-start), no CLOSE verb.
    appendShapePolygon(shape, [0, 0, 50, 0, 25, 40]);
    const region = getShapeStrokeRegions(shape.data.commands)![0];
    expect(tessellateStrokePath(region.path, region.style)).not.toBeNull();
  });

  it('keeps a pathological centerline as a region so the renderer can select raster fallback', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 6, 0x0000ffff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    appendShapePath(
      shape,
      [PathCommand.MOVE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.LINE_TO, PathCommand.CLOSE],
      [0, 0, 40, 40, 0, 40, 40, 0],
      'nonZero',
    );
    const region = getShapeStrokeRegions(shape.data.commands)![0];
    expect(tessellateStrokePath(region.path, region.style)).toBeNull();
  });

  it('ignores an UNSTROKED closed primitive and still strokes a later open line (span-aware)', () => {
    const shape = createShape();
    // Rectangle drawn with no active lineStyle — it never reaches a centerline, so it must NOT force the
    // whole shape to the raster fallback. The later open stroked line still yields one region.
    appendShapeRectangle(shape, 0, 0, 100, 50);
    appendShapeLineStyle(shape, 6, 0xff0000ff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 4,
    });
    appendShapeMoveTo(shape, 10, 80);
    appendShapeLineTo(shape, 90, 80);
    const regions = getShapeStrokeRegions(shape.data.commands);
    expect(regions).not.toBeNull();
    expect(regions!.length).toBe(1);
    expect(regions![0].color).toBe(0xff0000ff);
  });

  it('defers a gradient/bitmap stroke to the raster path (null)', () => {
    const gradientStroke: ShapeCommandToken[] = ['lineGradientStyle', 1, 0, 'moveTo', 2, 0, 0, 'lineTo', 2, 50, 0];
    expect(getShapeStrokeRegions(gradientStroke)).toBeNull();
  });
});

describe('hasNonSolidShapeStroke', () => {
  it('is true only for a gradient or bitmap stroke, not a solid lineStyle', () => {
    const solid = createShape();
    appendShapeLineStyle(solid, 3, 0x000000ff);
    expect(hasNonSolidShapeStroke(solid.data.commands)).toBe(false);
    expect(hasNonSolidShapeStroke(['lineGradientStyle', 1, 0] as ShapeCommandToken[])).toBe(true);
    expect(hasNonSolidShapeStroke(['lineTextureStyle', 1, 0] as ShapeCommandToken[])).toBe(true);
  });
});
