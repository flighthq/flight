import { setRectangle } from '@flighthq/geometry/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import {
  appendShapeBeginFill,
  appendShapeDrawTriangles,
  appendShapeRectangle,
  createShape,
} from '@flighthq/shape/contract';
import { ShapeKind } from '@flighthq/shape/contract';

import { findGraphHitTargetPrecise, hitTestGraphLocalBounds, registerHitTest } from './hitTests.ts';
import { setNodeHitTestEnabled } from './nodeInteractionState.ts';
import { registerShapeDrawTrianglesHitTest } from './registerShapeDrawTrianglesHitTest.ts';
import { registerShapeHitTest } from './registerShapeHitTest.ts';

function triangleShape(): ReturnType<typeof createShape> {
  const shape = createShape();
  appendShapeBeginFill(shape, 0xff0000ff, 1);
  // A clockwise triangle in the top-left, a culled clockwise one at bottom-right, and a rectangle after.
  appendShapeDrawTriangles(shape, [0, 0, 40, 0, 0, 40], null, null, 'none');
  appendShapeDrawTriangles(shape, [60, 60, 100, 60, 60, 100], null, null, 'positive');
  appendShapeRectangle(shape, 60, 0, 20, 20);
  setRectangle(getNodeLocalBoundsRectangle(shape), 0, 0, 100, 100);
  setNodeHitTestEnabled(shape, true);
  return shape;
}

describe('registerShapeDrawTrianglesHitTest', () => {
  it('hits inside surviving triangles and the geometry after them, and misses culled ones', () => {
    registerHitTest(ShapeKind, hitTestGraphLocalBounds);
    registerShapeDrawTrianglesHitTest();
    const shape = triangleShape();
    expect(findGraphHitTargetPrecise(shape, 5, 5)).toBe(shape);
    // Inside the bounding box but past the triangle's hypotenuse.
    expect(findGraphHitTargetPrecise(shape, 35, 35)).toBeNull();
    expect(findGraphHitTargetPrecise(shape, 65, 65)).toBeNull();
    expect(findGraphHitTargetPrecise(shape, 70, 10)).toBe(shape);
  });

  it('replaces the plain shape provider, which finds no solid fill in a shape carrying triangles', () => {
    registerHitTest(ShapeKind, hitTestGraphLocalBounds);
    registerShapeHitTest();
    const shape = triangleShape();
    expect(findGraphHitTargetPrecise(shape, 5, 5)).toBeNull();
    registerShapeDrawTrianglesHitTest();
    expect(findGraphHitTargetPrecise(shape, 5, 5)).toBe(shape);
  });
});
