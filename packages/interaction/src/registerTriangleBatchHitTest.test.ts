import {
  createTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
} from '@flighthq/trianglebatch/contract';
import type { TriangleBatch } from '@flighthq/trianglebatch/contract';

import type { HitTestResult } from './contract.interaction-types.ts';
import { describeGraphHit } from './hitTests.ts';
import { registerTriangleBatchHitTest } from './registerTriangleBatchHitTest.ts';

function subIndexAt(batch: TriangleBatch, x: number, y: number): number {
  const out: HitTestResult = { localX: 0, localY: 0, node: batch, subIndex: -2 };
  describeGraphHit(batch, x, y, out);
  return out.subIndex;
}

// A 10x10 square of two triangles, plus a third triangle at (20..30, 0..10) and a gap between them.
function batch(): TriangleBatch {
  const out = createTriangleBatch();
  resizeTriangleBatch(out, 7, 9);
  setTriangleBatchPositionRange(out, 0, [0, 0, 10, 0, 10, 10, 0, 10, 20, 0, 30, 0, 20, 10]);
  setTriangleBatchIndexRange(out, 0, [0, 1, 2, 0, 2, 3, 4, 5, 6]);
  return out;
}

beforeAll(() => {
  registerTriangleBatchHitTest();
});

describe('registerTriangleBatchHitTest', () => {
  it('resolves the point to the frontmost triangle covering it', () => {
    const value = batch();
    expect(subIndexAt(value, 8, 2)).toBe(0);
    expect(subIndexAt(value, 2, 8)).toBe(1);
    // The shared diagonal belongs to the later triangle.
    expect(subIndexAt(value, 5, 5)).toBe(1);
    expect(subIndexAt(value, 22, 2)).toBe(2);
  });

  it('misses the gap between triangles and the hypotenuse side of the third', () => {
    const value = batch();
    expect(subIndexAt(value, 15, 5)).toBe(-1);
    expect(subIndexAt(value, 28, 8)).toBe(-1);
  });

  it('tests in local space under the node transform', () => {
    const value = batch();
    value.x = 100;
    expect(subIndexAt(value, 108, 2)).toBe(0);
    expect(subIndexAt(value, 8, 2)).toBe(-1);
  });
});
