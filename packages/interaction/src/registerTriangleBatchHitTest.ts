import { inverseMatrixTransformPointXY } from '@flighthq/geometry/contract';
import { getNodeWorldMatrix } from '@flighthq/node/contract';
import type { NodeAny } from '@flighthq/node/contract';
import type { Node2D } from '@flighthq/scene2d/contract';
import { TriangleBatchKind, hitTestTriangleBatchPointXY } from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import { registerHitTestPrecise } from './hitTests.ts';

/**
 * Opt-in exact hit provider for triangle batches: the point resolves to the *triangle* under it, so
 * `describeGraphHit`'s `subIndex` becomes the triangle index (its first index is `subIndex * 3`).
 *
 * The test runs in the batch's local space through `hitTestTriangleBatchPointXY`, so it agrees with the
 * renderers: the last triangle drawn wins a shared point, edges count as inside, and culled, zero-area
 * and out-of-range triangles never hit. A point between triangles is a miss rather than a bounds hit.
 * Registered separately so the per-triangle walk is never paid by a scene that only needs bounds.
 */
export function registerTriangleBatchHitTest(): void {
  registerHitTestPrecise(TriangleBatchKind, resolveTriangleBatchTriangleIndex);
}

// -1 when no triangle covers the point; otherwise the index of the frontmost triangle that does.
function resolveTriangleBatchTriangleIndex(source: NodeAny, x: number, y: number): number {
  inverseMatrixTransformPointXY(_localPoint, getNodeWorldMatrix(source as Node2D), x, y);
  return hitTestTriangleBatchPointXY(source as TriangleBatch, _localPoint.x, _localPoint.y);
}

const _localPoint = { x: 0, y: 0 };
