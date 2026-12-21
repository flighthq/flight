import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { copyRectangle, createRectangle, reserveFloat32Array } from '@flighthq/geometry/contract';
import type { Rectangle, Vector2Like } from '@flighthq/geometry/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import { invalidateNodeLocalBounds } from '@flighthq/node/contract';
import type { BoundsNode, MethodsOf } from '@flighthq/node/contract';
import { createNode2D, createNode2DRuntime, getNode2DRuntime } from '@flighthq/scene2d/contract';
import type { Node2DFields } from '@flighthq/scene2d/contract';
import { createSignal } from '@flighthq/signals/contract';

import { TriangleBatchKind } from './types.ts';
import type {
  TriangleBatch,
  TriangleBatchData,
  TriangleBatchExplanation,
  TriangleBatchGuard,
  TriangleBatchRuntime,
  TriangleBatchSignals,
} from './types.ts';

/** Empties `target`, keeping its allocated capacity. Fires `onCleared` when signals are enabled. */
export function clearTriangleBatch(target: TriangleBatch): void {
  target.data.vertexCount = 0;
  target.data.indexCount = 0;
  invalidateTriangleBatch(target);
  const signals = getTriangleBatchSignals(target);
  if (signals !== null) signals.onCleared.emit(undefined);
}

/** Drops the per-vertex colors, so every vertex draws opaque white again. */
export function clearTriangleBatchColors(target: TriangleBatch): void {
  if (target.data.colors === null) return;
  target.data.colors = null;
  invalidateTriangleBatch(target);
}

/**
 * Deep-copies `source` into a new batch with independent arrays and a fresh runtime. The texture is shared,
 * since it is an identity rather than payload.
 */
export function cloneTriangleBatch(source: Readonly<TriangleBatch>): TriangleBatch {
  const src = source.data;
  const out = createTriangleBatch();
  const data = out.data;
  data.attributes = cloneTriangleBatchAttributes(src.attributes ?? null);
  data.colors = src.colors !== null ? src.colors.slice() : null;
  data.culling = src.culling;
  data.indexCount = src.indexCount;
  data.indices = src.indices.slice();
  data.positions = src.positions.slice();
  data.texture = src.texture;
  data.uvs = src.uvs.slice();
  data.vertexCount = src.vertexCount;
  return out;
}

/**
 * Writes the local bounds of every vertex a drawn triangle uses into `out`: whole triangles only, and none
 * that names a vertex past `vertexCount`. An empty batch has empty bounds at the origin. Malformed index data
 * is reported to the installed guard (see `enableTriangleBatchGuards`).
 */
export function computeTriangleBatchLocalBoundsRectangle(out: Rectangle, source: Readonly<TriangleBatch>): void {
  const { indexCount, indices, positions, vertexCount } = source.data;
  let minX = Infinity;
  let minY = Infinity;
  let maxX = -Infinity;
  let maxY = -Infinity;
  const end = indexCount - (indexCount % 3);
  for (let i = 0; i < end; i += 3) {
    const a = indices[i];
    const b = indices[i + 1];
    const c = indices[i + 2];
    if (a >= vertexCount || b >= vertexCount || c >= vertexCount) continue;
    for (let k = 0; k < 3; k++) {
      const v = k === 0 ? a : k === 1 ? b : c;
      const x = positions[v * 2];
      const y = positions[v * 2 + 1];
      if (x < minX) minX = x;
      if (y < minY) minY = y;
      if (x > maxX) maxX = x;
      if (y > maxY) maxY = y;
    }
  }
  if (minX > maxX) {
    out.x = 0;
    out.y = 0;
    out.width = 0;
    out.height = 0;
  } else {
    out.x = minX;
    out.y = minY;
    out.width = maxX - minX;
    out.height = maxY - minY;
  }
  if (_guard !== null) {
    const explanation = explainTriangleBatch(source);
    if (explanation.status !== 'complete') _guard(source, explanation);
  }
}

export function createTriangleBatch(): TriangleBatch {
  return createNode2D(TriangleBatchKind, createTriangleBatchData, createTriangleBatchRuntime) as TriangleBatch;
}

export function createTriangleBatchData(): TriangleBatchData {
  const out = allocateEntity<TriangleBatchData>();
  initializeTriangleBatchData(out);
  return out;
}

export function createTriangleBatchRuntime(): TriangleBatchRuntime {
  const runtime = createNode2DRuntime(defaultMethods) as TriangleBatchRuntime;
  runtime.localBoundsRectangle = null;
  runtime.localBoundsVersion = -1;
  return runtime;
}

export function createTriangleBatchSignals(): TriangleBatchSignals {
  const out = allocateEntity<TriangleBatchSignals>();
  initializeTriangleBatchSignals(out);
  return out;
}

/**
 * Opt-in signals for a batch: returns the group attached to `target`, creating it on the first call. Zero
 * cost until enabled. Use `getTriangleBatchSignals` to read without creating.
 */
export function enableTriangleBatchSignals(target: TriangleBatch): TriangleBatchSignals {
  const s = target as TriangleBatchWithSignals;
  return (s[triangleBatchSignalsSlot] ??= createTriangleBatchSignals());
}

/**
 * Why `source` would not draw every live index, as plain data: indices past the last whole triangle, and
 * indices naming no live vertex. A `complete` batch draws `indexCount / 3` triangles.
 */
export function explainTriangleBatch(source: Readonly<TriangleBatch>): TriangleBatchExplanation {
  const { indexCount, indices, vertexCount } = source.data;
  const partialTriangleIndexCount = indexCount % 3;
  const end = indexCount - partialTriangleIndexCount;
  let outOfRangeIndexCount = 0;
  let triangleCount = 0;
  for (let i = 0; i < end; i += 3) {
    let missing = 0;
    for (let k = 0; k < 3; k++) if (indices[i + k] >= vertexCount) missing++;
    outOfRangeIndexCount += missing;
    if (missing === 0) triangleCount++;
  }
  const status =
    outOfRangeIndexCount > 0 ? 'out-of-range-indices' : partialTriangleIndexCount > 0 ? 'partial-triangle' : 'complete';
  return {
    outOfRangeIndexCount,
    partialTriangleIndexCount,
    status,
    triangleCount,
  };
}

/** The number of indices `target` holds room for without reallocating. */
export function getTriangleBatchIndexCapacity(source: Readonly<TriangleBatch>): number {
  return source.data.indices.length;
}

export function getTriangleBatchRuntime(source: Readonly<TriangleBatch>): Readonly<TriangleBatchRuntime> {
  return getNode2DRuntime(source) as TriangleBatchRuntime;
}

/** Returns the signals attached to `source`, or `null` if not yet enabled. */
export function getTriangleBatchSignals(source: Readonly<TriangleBatch>): TriangleBatchSignals | null {
  return (source as TriangleBatchWithSignals)[triangleBatchSignalsSlot] ?? null;
}

/** The number of vertices `target` holds room for without reallocating. */
export function getTriangleBatchVertexCapacity(source: Readonly<TriangleBatch>): number {
  const data = source.data;
  return Math.min((data.positions.length / 2) | 0, (data.uvs.length / 3) | 0);
}

export function hitTestTriangleBatchPoint(source: Readonly<TriangleBatch>, point: Readonly<Vector2Like>): number {
  return hitTestTriangleBatchPointXY(source, point.x, point.y);
}

/**
 * Returns the index of the topmost triangle (the last drawn) whose area contains the local point `(x, y)`, or
 * -1 for a miss. Exact: the point is tested against each triangle's edges, edges included, so rotated and
 * sheared triangles hit only inside their own outline. Triangles a renderer would not draw — culled, zero-area
 * or naming a vertex past `vertexCount` — never hit.
 */
export function hitTestTriangleBatchPointXY(source: Readonly<TriangleBatch>, x: number, y: number): number {
  const { culling, indexCount, indices, positions, vertexCount } = source.data;
  for (let t = ((indexCount / 3) | 0) - 1; t >= 0; t--) {
    const a = indices[t * 3];
    const b = indices[t * 3 + 1];
    const c = indices[t * 3 + 2];
    if (a >= vertexCount || b >= vertexCount || c >= vertexCount) continue;
    const ax = positions[a * 2];
    const ay = positions[a * 2 + 1];
    const bx = positions[b * 2];
    const by = positions[b * 2 + 1];
    const cx = positions[c * 2];
    const cy = positions[c * 2 + 1];
    const d1 = (bx - ax) * (y - ay) - (by - ay) * (x - ax);
    const d2 = (cx - bx) * (y - by) - (cy - by) * (x - bx);
    const d3 = (ax - cx) * (y - cy) - (ay - cy) * (x - cx);
    const hasNegative = d1 < 0 || d2 < 0 || d3 < 0;
    const hasPositive = d1 > 0 || d2 > 0 || d3 > 0;
    // A zero-area triangle covers no area, and a culled one is not drawn; neither hits.
    const area = (bx - ax) * (cy - ay) - (by - ay) * (cx - ax);
    if (area === 0 || (culling === 'positive' && area > 0) || (culling === 'negative' && area < 0)) continue;
    if (!(hasNegative && hasPositive)) return t;
  }
  return -1;
}

export function initializeTriangleBatchData(out: EntityConstruction<TriangleBatchData>): void {
  out.colors = null;
  out.culling = 'none';
  out.indexCount = 0;
  out.indices = new Uint32Array();
  out.positions = new Float32Array();
  out.texture = null;
  out.uvs = new Float32Array();
  out.version = 0;
  out.vertexCount = 0;
}

export function initializeTriangleBatchSignals(out: EntityConstruction<TriangleBatchSignals>): void {
  out.onCleared = createSignal();
  out.onInvalidated = createSignal();
}

/**
 * Bumps the batch's payload version and invalidates its local bounds. Flight's own mutators call this; call
 * it yourself after writing the arrays or counts directly, which is the designed path for per-frame deform
 * loops. Fires `onInvalidated` with the new version when signals are enabled.
 */
export function invalidateTriangleBatch(target: TriangleBatch): void {
  target.data.version = (target.data.version + 1) >>> 0;
  invalidateNodeLocalBounds(target);
  const signals = getTriangleBatchSignals(target);
  if (signals !== null) signals.onInvalidated.emit(target.data.version);
}

/**
 * Grows `target`'s arrays to hold at least `vertexCapacity` vertices and `indexCapacity` indices, keeping
 * their contents. Never shrinks; the payload does not change, so the version does not move.
 */
export function reserveTriangleBatch(target: TriangleBatch, vertexCapacity: number, indexCapacity: number): void {
  const data = target.data;
  if (getTriangleBatchVertexCapacity(target) < vertexCapacity) {
    data.positions = reserveFloat32Array(data.positions, vertexCapacity * 2);
    data.uvs = reserveFloat32Array(data.uvs, vertexCapacity * 3);
  }
  if (data.colors !== null && data.colors.length < vertexCapacity) {
    data.colors = growUint32Array(data.colors, vertexCapacity, WHITE);
  }
  if (data.indices.length < indexCapacity) data.indices = growUint32Array(data.indices, indexCapacity, 0);
}

/**
 * Sets the live vertex and index counts, growing capacity (doubling) when needed. New vertices start at the
 * origin with UVW (0, 0, 0) and, when colors are on, opaque white; new indices start at 0.
 */
export function resizeTriangleBatch(target: TriangleBatch, vertexCount: number, indexCount: number): void {
  const data = target.data;
  const vertexCapacity = getTriangleBatchVertexCapacity(target);
  const indexCapacity = data.indices.length;
  reserveTriangleBatch(
    target,
    vertexCapacity < vertexCount ? Math.max(vertexCount, vertexCapacity * 2) : vertexCapacity,
    indexCapacity < indexCount ? Math.max(indexCount, indexCapacity * 2) : indexCapacity,
  );
  data.vertexCount = vertexCount;
  data.indexCount = indexCount;
  invalidateTriangleBatch(target);
}

/**
 * Writes packed 0xRRGGBBAA colors (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`) for vertices
 * `[start, start + colors.length)`, turning per-vertex color on
 * (every other vertex starts opaque white). No-ops when the range leaves `[0, vertexCount)`.
 */
export function setTriangleBatchColorRange(
  target: TriangleBatch,
  start: number,
  colors: Readonly<ArrayLike<number>>,
): void {
  const data = target.data;
  if (!isTriangleBatchRange(start, colors.length, data.vertexCount)) return;
  if (data.colors === null || data.colors.length < data.vertexCount) {
    data.colors = growUint32Array(data.colors ?? new Uint32Array(), getTriangleBatchVertexCapacity(target), WHITE);
  }
  for (let k = 0; k < colors.length; k++) data.colors[start + k] = colors[k] >>> 0;
  invalidateTriangleBatch(target);
}

/** Installs (or clears, with null) the hook bounds computation reports malformed index data to. */
export function setTriangleBatchGuard(guard: TriangleBatchGuard | null): void {
  _guard = guard;
}

/**
 * Writes vertex indices `[start, start + indices.length)`. No-ops when the range leaves `[0, indexCount)`.
 * An index naming no live vertex is kept, and the triangle using it is not drawn.
 */
export function setTriangleBatchIndexRange(
  target: TriangleBatch,
  start: number,
  indices: Readonly<ArrayLike<number>>,
): void {
  const data = target.data;
  if (!isTriangleBatchRange(start, indices.length, data.indexCount)) return;
  for (let k = 0; k < indices.length; k++) data.indices[start + k] = indices[k] >>> 0;
  invalidateTriangleBatch(target);
}

/**
 * Writes (x, y) pairs for vertices `[start, start + positions.length / 2)`. No-ops when the range leaves
 * `[0, vertexCount)` or the pairs are uneven.
 */
export function setTriangleBatchPositionRange(
  target: TriangleBatch,
  start: number,
  positions: Readonly<ArrayLike<number>>,
): void {
  writeTriangleBatchTuples(target, target.data.positions, 2, start, positions);
}

/**
 * Writes (u, v, w) triples for vertices `[start, start + uvs.length / 3)`: u and v normalized over the
 * texture view, w the reserved perspective slot (pass 1). No-ops when the range leaves `[0, vertexCount)` or
 * the triples are uneven.
 */
export function setTriangleBatchUvRange(target: TriangleBatch, start: number, uvs: Readonly<ArrayLike<number>>): void {
  writeTriangleBatchTuples(target, target.data.uvs, 3, start, uvs);
}

// A local-bounds rectangle cached on the runtime and recomputed when the payload version moves.
function cloneTriangleBatchAttributes(
  source: Readonly<Record<string, ShaderAttribute>> | null,
): Record<string, ShaderAttribute> | null {
  if (source === null) return null;
  const out: Record<string, ShaderAttribute> = {};
  for (const name of Object.keys(source)) {
    out[name] = {
      components: source[name].components,
      values: source[name].values.slice(),
    };
  }
  return out;
}

function computeCachedTriangleBatchLocalBounds(out: Rectangle, source: Readonly<BoundsNode<Node2DFields>>): void {
  const batch = source as TriangleBatch;
  const runtime = getNode2DRuntime(batch) as TriangleBatchRuntime;
  if (runtime.localBoundsRectangle === null || runtime.localBoundsVersion !== batch.data.version) {
    runtime.localBoundsRectangle ??= createRectangle();
    computeTriangleBatchLocalBoundsRectangle(runtime.localBoundsRectangle, batch);
    runtime.localBoundsVersion = batch.data.version;
  }
  copyRectangle(out, runtime.localBoundsRectangle);
}

function growUint32Array(source: Uint32Array, length: number, fill: number): Uint32Array {
  if (source.length >= length) return source;
  const out = new Uint32Array(length);
  out.set(source);
  out.fill(fill, source.length);
  return out;
}

function isTriangleBatchRange(start: number, length: number, count: number): boolean {
  return Number.isInteger(start) && start >= 0 && start + length <= count;
}

function writeTriangleBatchTuples(
  target: TriangleBatch,
  array: Float32Array,
  stride: number,
  start: number,
  values: Readonly<ArrayLike<number>>,
): void {
  if (values.length % stride !== 0) return;
  if (!isTriangleBatchRange(start, values.length / stride, target.data.vertexCount)) return;
  for (let k = 0; k < values.length; k++) array[start * stride + k] = values[k];
  invalidateTriangleBatch(target);
}

const defaultMethods: Partial<MethodsOf<TriangleBatchRuntime>> = {
  computeLocalBoundsRectangle: computeCachedTriangleBatchLocalBounds,
};

const triangleBatchSignalsSlot = Symbol('triangleBatchSignals');

interface TriangleBatchWithSignals {
  [triangleBatchSignalsSlot]?: TriangleBatchSignals;
}

const WHITE = 0xffffffff;

let _guard: TriangleBatchGuard | null = null;
