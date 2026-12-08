import { inverseMatrixTransformPointXY } from '@flighthq/geometry/contract';
import { getNodeWorldMatrix } from '@flighthq/node/contract';
import type { NodeAny } from '@flighthq/node/contract';
import { containsPathPoint } from '@flighthq/path/contract';
import type { Node2D } from '@flighthq/scene2d/contract';
import { expandShapeDrawTrianglesCommands, getShapeFillRegions } from '@flighthq/shape/contract';
import type { Shape, ShapeCommandToken } from '@flighthq/shape/contract';
import { MorphShapeKind, Scale9ShapeKind, ShapeKind } from '@flighthq/shape/contract';

import { registerHitTestPrecise } from './hitTests.ts';

/**
 * Opt-in exact hit provider for shapes that carry condensed triangles: the `*Precise` queries then hit
 * a Shape/MorphShape/Scale9Shape where the point falls inside a surviving triangle's fill as well as
 * inside its other filled geometry. It replaces `registerShapeHitTest` for those kinds, which treats a
 * shape carrying triangles as having no solid fill. Culled and degenerate triangles never hit, and like
 * every texture fill, a textured triangle is not hit-tested.
 */
export function registerShapeDrawTrianglesHitTest(): void {
  registerHitTestPrecise(MorphShapeKind, hitTestShapeDrawTrianglesFill);
  registerHitTestPrecise(ShapeKind, hitTestShapeDrawTrianglesFill);
  registerHitTestPrecise(Scale9ShapeKind, hitTestShapeDrawTrianglesFill);
}

// Returns 0 when the point is inside any fill region of the expanded stream, -1 otherwise.
function hitTestShapeDrawTrianglesFill(source: NodeAny, x: number, y: number): number {
  const expanded = _expanded;
  expandShapeDrawTrianglesCommands(expanded, (source as Shape).data.commands);
  const regions = getShapeFillRegions(expanded);
  expanded.length = 0;
  if (regions === null) return -1;

  inverseMatrixTransformPointXY(_localPoint, getNodeWorldMatrix(source as Node2D), x, y);
  for (const region of regions) {
    if (containsPathPoint(region.path, _localPoint.x, _localPoint.y)) return 0;
  }
  return -1;
}

const _expanded: ShapeCommandToken[] = [];
const _localPoint = { x: 0, y: 0 };
