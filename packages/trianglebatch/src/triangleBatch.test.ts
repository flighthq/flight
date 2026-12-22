import { createRectangle, createVector2 } from '@flighthq/geometry/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import { connectSignal } from '@flighthq/signals/contract';

import {
  clearTriangleBatch,
  clearTriangleBatchColors,
  cloneTriangleBatch,
  computeTriangleBatchLocalBoundsRectangle,
  createTriangleBatch,
  createTriangleBatchData,
  createTriangleBatchRuntime,
  createTriangleBatchSignals,
  enableTriangleBatchSignals,
  explainTriangleBatch,
  getTriangleBatchIndexCapacity,
  getTriangleBatchRuntime,
  getTriangleBatchSignals,
  getTriangleBatchVertexCapacity,
  hitTestTriangleBatchPoint,
  hitTestTriangleBatchPointXY,
  initializeTriangleBatchData,
  initializeTriangleBatchSignals,
  invalidateTriangleBatch,
  reserveTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchColorRange,
  setTriangleBatchGuard,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
  setTriangleBatchUvRange,
} from './triangleBatch.ts';
import type { TriangleBatch } from './types.ts';
import { TriangleBatchKind } from './types.ts';

// Two triangles making a 10x10 square at the origin, plus a third over (20..30, 0..10).
function squareBatch(): TriangleBatch {
  const batch = createTriangleBatch();
  resizeTriangleBatch(batch, 7, 9);
  setTriangleBatchPositionRange(batch, 0, [0, 0, 10, 0, 10, 10, 0, 10, 20, 0, 30, 0, 20, 10]);
  setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 2, 3, 4, 5, 6]);
  return batch;
}

afterEach(() => setTriangleBatchGuard(null));

describe('clearTriangleBatch', () => {
  it('empties the batch, keeps capacity, bumps the version and fires onCleared', () => {
    const batch = squareBatch();
    const cleared = vi.fn();
    connectSignal(enableTriangleBatchSignals(batch).onCleared, cleared);
    const version = batch.data.version;
    clearTriangleBatch(batch);
    expect([batch.data.vertexCount, batch.data.indexCount]).toEqual([0, 0]);
    expect(getTriangleBatchVertexCapacity(batch)).toBeGreaterThanOrEqual(7);
    expect(batch.data.version).toBeGreaterThan(version);
    expect(cleared).toHaveBeenCalledOnce();
  });
});

describe('clearTriangleBatchColors', () => {
  it('drops per-vertex colors', () => {
    const batch = squareBatch();
    setTriangleBatchColorRange(batch, 0, [0xff0000ff]);
    clearTriangleBatchColors(batch);
    expect(batch.data.colors).toBeNull();
  });
});

describe('cloneTriangleBatch', () => {
  it('deep-copies the attribute streams', () => {
    const source = createTriangleBatch();
    source.data.attributes = {
      wave: { components: 1, values: new Float32Array([0.5, 0.25]) },
    };
    const clone = cloneTriangleBatch(source);
    expect(clone.data.attributes?.wave.values).not.toBe(source.data.attributes.wave.values);
    expect(Array.from(clone.data.attributes?.wave.values ?? [])).toEqual([0.5, 0.25]);
    expect(cloneTriangleBatch(createTriangleBatch()).data.attributes).toBeUndefined();
  });

  it('copies the arrays and shares the texture', () => {
    const batch = squareBatch();
    setTriangleBatchColorRange(batch, 0, [0x112233ff]);
    const clone = cloneTriangleBatch(batch);
    expect(clone.kind).toBe(TriangleBatchKind);
    expect(clone.data.positions).toEqual(batch.data.positions);
    expect(clone.data.positions).not.toBe(batch.data.positions);
    expect(clone.data.colors![0]).toBe(0x112233ff);
    expect([clone.data.vertexCount, clone.data.indexCount]).toEqual([7, 9]);
    expect(clone.data.texture).toBe(batch.data.texture);
    expect(clone.data.culling).toBe('none');
  });
});

describe('computeTriangleBatchLocalBoundsRectangle', () => {
  it('bounds the vertices whole, in-range triangles use', () => {
    const batch = squareBatch();
    const out = createRectangle();
    computeTriangleBatchLocalBoundsRectangle(out, batch);
    expect([out.x, out.y, out.width, out.height]).toEqual([0, 0, 30, 10]);
    // A triangle naming a vertex past vertexCount, and a partial triple, add nothing.
    resizeTriangleBatch(batch, 7, 14);
    setTriangleBatchIndexRange(batch, 9, [0, 1, 99, 4, 5]);
    computeTriangleBatchLocalBoundsRectangle(out, batch);
    expect([out.x, out.width]).toEqual([0, 30]);
  });

  it('is empty at the origin for an empty batch', () => {
    const out = createRectangle(5, 5, 5, 5);
    computeTriangleBatchLocalBoundsRectangle(out, createTriangleBatch());
    expect([out.x, out.y, out.width, out.height]).toEqual([0, 0, 0, 0]);
  });

  it('reports malformed index data to the guard', () => {
    const guard = vi.fn();
    setTriangleBatchGuard(guard);
    const batch = squareBatch();
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    expect(guard).not.toHaveBeenCalled();
    setTriangleBatchIndexRange(batch, 0, [9]);
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    expect(guard.mock.calls[0][1].status).toBe('out-of-range-indices');
  });

  it('feeds the node local bounds, recomputing when the version moves', () => {
    const batch = squareBatch();
    expect(getNodeLocalBoundsRectangle(batch).width).toBe(30);
    setTriangleBatchPositionRange(batch, 5, [50, 0]);
    expect(getNodeLocalBoundsRectangle(batch).width).toBe(50);
    batch.data.positions[10] = 70;
    expect(getNodeLocalBoundsRectangle(batch).width).toBe(50);
    invalidateTriangleBatch(batch);
    expect(getNodeLocalBoundsRectangle(batch).width).toBe(70);
  });
});

describe('createTriangleBatch', () => {
  it('creates an empty TriangleBatch node', () => {
    const batch = createTriangleBatch();
    expect(batch.kind).toBe(TriangleBatchKind);
    expect([batch.data.vertexCount, batch.data.indexCount, batch.data.version]).toEqual([0, 0, 0]);
    expect(batch.data.indices).toBeInstanceOf(Uint32Array);
    expect(batch.data.attributes ?? null).toBeNull();
    expect(batch.data.colors).toBeNull();
    expect(batch.data.texture).toBeNull();
  });
});

describe('createTriangleBatchData', () => {
  it('creates empty data', () => {
    expect(createTriangleBatchData().positions.length).toBe(0);
  });
});

describe('createTriangleBatchRuntime', () => {
  it('starts with no cached bounds', () => {
    const runtime = createTriangleBatchRuntime();
    expect(runtime.localBoundsRectangle).toBeNull();
    expect(runtime.localBoundsVersion).toBe(-1);
  });
});

describe('createTriangleBatchSignals', () => {
  it('creates both signals', () => {
    const signals = createTriangleBatchSignals();
    expect(signals.onCleared).toBeDefined();
    expect(signals.onInvalidated).toBeDefined();
  });
});

describe('enableTriangleBatchSignals', () => {
  it('creates the group once and reports each new version', () => {
    const batch = createTriangleBatch();
    expect(getTriangleBatchSignals(batch)).toBeNull();
    const signals = enableTriangleBatchSignals(batch);
    expect(enableTriangleBatchSignals(batch)).toBe(signals);
    const versions: number[] = [];
    connectSignal(signals.onInvalidated, (version) => {
      versions.push(version);
    });
    resizeTriangleBatch(batch, 3, 3);
    invalidateTriangleBatch(batch);
    expect(versions).toEqual([1, 2]);
  });
});

describe('explainTriangleBatch', () => {
  it('counts drawn triangles, out-of-range indices and a partial triangle', () => {
    const batch = squareBatch();
    expect(explainTriangleBatch(batch)).toEqual({
      outOfRangeIndexCount: 0,
      partialTriangleIndexCount: 0,
      status: 'complete',
      triangleCount: 3,
    });
    resizeTriangleBatch(batch, 7, 11);
    setTriangleBatchIndexRange(batch, 9, [1, 2]);
    expect(explainTriangleBatch(batch).status).toBe('partial-triangle');
    setTriangleBatchIndexRange(batch, 0, [7, 8]);
    expect(explainTriangleBatch(batch)).toEqual({
      outOfRangeIndexCount: 2,
      partialTriangleIndexCount: 2,
      status: 'out-of-range-indices',
      triangleCount: 2,
    });
  });
});

describe('getTriangleBatchIndexCapacity', () => {
  it('reports reserved index room', () => {
    const batch = createTriangleBatch();
    reserveTriangleBatch(batch, 4, 12);
    expect(getTriangleBatchIndexCapacity(batch)).toBe(12);
  });
});

describe('getTriangleBatchRuntime', () => {
  it('returns the kind runtime', () => {
    expect(getTriangleBatchRuntime(createTriangleBatch()).localBoundsVersion).toBe(-1);
  });
});

describe('getTriangleBatchSignals', () => {
  it('is null until enabled', () => {
    const batch = createTriangleBatch();
    expect(getTriangleBatchSignals(batch)).toBeNull();
    expect(getTriangleBatchSignals(batch)).toBeNull();
  });
});

describe('getTriangleBatchVertexCapacity', () => {
  it('reports reserved vertex room', () => {
    const batch = createTriangleBatch();
    reserveTriangleBatch(batch, 5, 0);
    expect(getTriangleBatchVertexCapacity(batch)).toBe(5);
  });
});

describe('hitTestTriangleBatchPoint', () => {
  it('delegates to the XY form', () => {
    expect(hitTestTriangleBatchPoint(squareBatch(), createVector2(25, 2))).toBe(2);
  });
});

describe('hitTestTriangleBatchPointXY', () => {
  it('returns the topmost triangle containing the point, edges included', () => {
    const batch = squareBatch();
    expect(hitTestTriangleBatchPointXY(batch, 8, 2)).toBe(0);
    expect(hitTestTriangleBatchPointXY(batch, 2, 8)).toBe(1);
    // On the shared diagonal both triangles contain it; the later-drawn one is on top.
    expect(hitTestTriangleBatchPointXY(batch, 5, 5)).toBe(1);
    expect(hitTestTriangleBatchPointXY(batch, 28, 8)).toBe(-1);
    expect(hitTestTriangleBatchPointXY(batch, 15, 5)).toBe(-1);
  });

  it('never hits triangles the batch culls', () => {
    const batch = squareBatch();
    // Triangle 0 (0,0)-(10,0)-(10,10) runs clockwise in y-down space; triangle 1 too.
    batch.data.culling = 'positive';
    expect(hitTestTriangleBatchPointXY(batch, 8, 2)).toBe(-1);
    batch.data.culling = 'negative';
    expect(hitTestTriangleBatchPointXY(batch, 8, 2)).toBe(0);
  });

  it('ignores zero-area and out-of-range triangles', () => {
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 3, 6);
    setTriangleBatchPositionRange(batch, 0, [0, 0, 5, 5, 10, 10]);
    setTriangleBatchIndexRange(batch, 0, [0, 1, 2, 0, 1, 9]);
    expect(hitTestTriangleBatchPointXY(batch, 5, 5)).toBe(-1);
  });
});

describe('initializeTriangleBatchData', () => {
  it('writes the empty layout', () => {
    const data = createTriangleBatchData();
    data.vertexCount = 9;
    initializeTriangleBatchData(data);
    expect(data.vertexCount).toBe(0);
  });
});

describe('initializeTriangleBatchSignals', () => {
  it('writes fresh signals', () => {
    const signals = createTriangleBatchSignals();
    const before = signals.onCleared;
    initializeTriangleBatchSignals(signals);
    expect(signals.onCleared).not.toBe(before);
  });
});

describe('invalidateTriangleBatch', () => {
  it('bumps the version, wrapping at 32 bits', () => {
    const batch = createTriangleBatch();
    batch.data.version = 0xffffffff;
    invalidateTriangleBatch(batch);
    expect(batch.data.version).toBe(0);
  });
});

describe('reserveTriangleBatch', () => {
  it('grows without changing counts, contents or version, and never shrinks', () => {
    const batch = squareBatch();
    const version = batch.data.version;
    reserveTriangleBatch(batch, 100, 300);
    expect(getTriangleBatchVertexCapacity(batch)).toBe(100);
    expect(getTriangleBatchIndexCapacity(batch)).toBe(300);
    expect(batch.data.positions[2]).toBe(10);
    expect([batch.data.vertexCount, batch.data.version]).toEqual([7, version]);
    reserveTriangleBatch(batch, 1, 1);
    expect(getTriangleBatchVertexCapacity(batch)).toBe(100);
  });
});

describe('resizeTriangleBatch', () => {
  it('sets the counts and doubles capacity when growing', () => {
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 4, 6);
    resizeTriangleBatch(batch, 5, 9);
    expect(getTriangleBatchVertexCapacity(batch)).toBe(8);
    expect(getTriangleBatchIndexCapacity(batch)).toBe(12);
    expect([batch.data.vertexCount, batch.data.indexCount]).toEqual([5, 9]);
  });

  it('grows the colors with the vertices, new ones white', () => {
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 1, 0);
    setTriangleBatchColorRange(batch, 0, [0xff0000ff]);
    resizeTriangleBatch(batch, 3, 0);
    expect(Array.from(batch.data.colors!.subarray(0, 3))).toEqual([0xff0000ff, 0xffffffff, 0xffffffff]);
  });
});

describe('setTriangleBatchColorRange', () => {
  it('turns colors on with every other vertex white, and refuses a range past vertexCount', () => {
    const batch = squareBatch();
    setTriangleBatchColorRange(batch, 2, [0x00ff00ff]);
    expect(batch.data.colors![1]).toBe(0xffffffff);
    expect(batch.data.colors![2]).toBe(0x00ff00ff);
    const version = batch.data.version;
    setTriangleBatchColorRange(batch, 6, [1, 2]);
    expect(batch.data.version).toBe(version);
  });
});

describe('setTriangleBatchGuard', () => {
  it('installs and clears the hook', () => {
    const guard = vi.fn();
    setTriangleBatchGuard(guard);
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 0, 1);
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    setTriangleBatchGuard(null);
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    expect(guard).toHaveBeenCalledOnce();
  });
});

describe('setTriangleBatchIndexRange', () => {
  it('writes indices inside indexCount only', () => {
    const batch = squareBatch();
    setTriangleBatchIndexRange(batch, 6, [6, 5, 4]);
    expect(Array.from(batch.data.indices.subarray(6, 9))).toEqual([6, 5, 4]);
    setTriangleBatchIndexRange(batch, 8, [0, 0]);
    expect(batch.data.indices[8]).toBe(4);
  });
});

describe('setTriangleBatchPositionRange', () => {
  it('writes pairs inside vertexCount only, and refuses uneven pairs', () => {
    const batch = squareBatch();
    setTriangleBatchPositionRange(batch, 6, [1, 2]);
    expect([batch.data.positions[12], batch.data.positions[13]]).toEqual([1, 2]);
    setTriangleBatchPositionRange(batch, 6, [3, 4, 5, 6]);
    setTriangleBatchPositionRange(batch, 0, [9]);
    expect([batch.data.positions[0], batch.data.positions[12]]).toEqual([0, 1]);
  });
});

describe('setTriangleBatchUvRange', () => {
  it('writes UV pairs and bumps the version', () => {
    const batch = squareBatch();
    const version = batch.data.version;
    setTriangleBatchUvRange(batch, 1, [1, 0, 1, 1, 1, 1]);
    expect(Array.from(batch.data.uvs.subarray(3, 9))).toEqual([1, 0, 1, 1, 1, 1]);
    expect(batch.data.version).toBe(version + 1);
    // Pairs are not a whole number of UVW triples.
    setTriangleBatchUvRange(batch, 0, [0.5, 0.5]);
    expect(batch.data.version).toBe(version + 1);
  });
});
