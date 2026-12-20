import type { ShapeCommandToken } from './contract.shape-types.ts';
import { createShape } from './shape.ts';
import {
  appendShapeEllipticalArcTo,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapeRectangle,
} from './shapeCommands.ts';
import { getShapeStrokeOutlineRegions } from './shapeStrokeOutline.ts';

describe('getShapeStrokeOutlineRegions', () => {
  it('converts a solid open stroke into a fill region with matching color and alpha', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0x12345680, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'square',
      joints: 'bevel',
      miterLimit: 4,
    });
    appendShapeMoveTo(shape, 0, 0);
    appendShapeLineTo(shape, 20, 0);

    const regions = getShapeStrokeOutlineRegions(shape.data.commands);

    expect(regions).not.toBeNull();
    expect(regions).toHaveLength(1);
    expect(regions![0]).toMatchObject({ color: 0x12345680 });
    expect(regions![0].path.commands.length).toBeGreaterThan(0);
  });

  it('converts an open elliptical arc into a fill outline', () => {
    const shape = createShape();
    appendShapeLineStyle(shape, 8, 0x123456ff);
    appendShapeMoveTo(shape, 0, 0);
    appendShapeEllipticalArcTo(shape, 50, 25, 0, false, true, 100, 0);

    const regions = getShapeStrokeOutlineRegions(shape.data.commands);

    expect(regions).not.toBeNull();
    expect(regions).toHaveLength(1);
    expect(regions![0].path.commands.length).toBeGreaterThan(0);
  });

  it('defers closed and non-solid strokes to the renderer fallback', () => {
    const closed = createShape();
    appendShapeLineStyle(closed, 8, 0x000000ff);
    appendShapeRectangle(closed, 0, 0, 20, 10);
    expect(getShapeStrokeOutlineRegions(closed.data.commands)).toBeNull();

    const gradient: ShapeCommandToken[] = ['lineGradientStyle', 1, 0];
    expect(getShapeStrokeOutlineRegions(gradient)).toBeNull();
  });
});
