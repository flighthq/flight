import type { Rectangle as RectangleRaw, Vector2Like } from '@flighthq/geometry/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import type {
  QuadBatch as QuadBatchRaw,
  QuadBatchData,
  QuadBatchSignals,
  QuadTransformType,
} from '@flighthq/quadbatch/contract';
import {
  QuadBatchKind,
  appendQuadBatchInstance,
  clearQuadBatch,
  cloneQuadBatch,
  compactQuadBatch,
  computeQuadBatchLocalBoundsRectangle,
  createQuadBatch,
  enableQuadBatchSignals,
  getQuadBatchCapacity,
  getQuadBatchInstanceId,
  getQuadBatchInstanceTransform,
  getQuadBatchSignals,
  hitTestQuadBatchPoint,
  hitTestQuadBatchPointExact,
  hitTestQuadBatchPointExactXY,
  hitTestQuadBatchPointXY,
  iterateQuadBatchInstances,
  removeQuadBatchInstance,
  reserveQuadBatch,
  resizeQuadBatch,
  setQuadBatchInstance,
  setQuadBatchInstanceMatrix,
  setQuadBatchInstanceRange,
  setQuadBatchInstanceTint,
  setQuadBatchLocalBoundsRectangle,
  setQuadBatchTransformType,
} from '@flighthq/quadbatch/contract';
import type { TextureAtlas as TextureAtlasRaw } from '@flighthq/textureatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';
import { TextureAtlas } from './textureAtlas.ts';
import type { Vector2 } from './vector2.ts';

export class QuadBatch extends Node2D {
  static {
    registerEntityClass(QuadBatchKind, QuadBatch);
  }

  declare readonly raw: QuadBatchRaw;

  constructor(raw: QuadBatchRaw = createQuadBatch()) {
    super(raw);
  }

  static override create(): QuadBatch {
    return new QuadBatch(createQuadBatch());
  }

  static override from(raw: QuadBatchRaw): QuadBatch {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof QuadBatch
        ? (new Class(raw) as QuadBatch)
        : new QuadBatch(raw);
    }
    if (wrapper instanceof QuadBatch) return wrapper;
    throw new TypeError('Cannot create QuadBatch: the entity already has a different wrapper');
  }

  get atlas(): TextureAtlas | null {
    const raw = this.raw.data.atlas;
    return raw === null || raw === undefined ? raw : TextureAtlas.from(raw);
  }

  set atlas(value: TextureAtlas | TextureAtlasRaw | null) {
    this.raw.data.atlas = value instanceof Entity ? value.raw : value;
  }

  get attributes(): Record<string, ShaderAttribute> | null | undefined {
    return this.raw.data.attributes;
  }

  set attributes(value: Record<string, ShaderAttribute> | null | undefined) {
    this.raw.data.attributes = value;
  }

  get capacity(): number {
    return getQuadBatchCapacity(this.raw);
  }

  override get data(): QuadBatchData {
    return this.raw.data;
  }

  override set data(value: QuadBatchData) {
    this.raw.data = value;
  }

  get ids(): Uint16Array {
    return this.raw.data.ids;
  }

  set ids(value: Uint16Array) {
    this.raw.data.ids = value;
  }

  get instanceCount(): number {
    return this.raw.data.instanceCount;
  }

  set instanceCount(value: number) {
    this.raw.data.instanceCount = value;
  }

  /** Returns the {@link QuadBatchSignals} attached to `source`, or `null` if not yet enabled. */
  get signals(): QuadBatchSignals | null {
    return getQuadBatchSignals(this.raw);
  }

  get transforms(): Float32Array {
    return this.raw.data.transforms;
  }

  set transforms(value: Float32Array) {
    this.raw.data.transforms = value;
  }

  get transformType(): QuadTransformType {
    return this.raw.data.transformType;
  }

  /**
   * Switches `target`'s `transformType`, re-striding the `transforms` buffer in place.
   * - `'vector2' → 'matrix3x2'`: each existing (x, y) pair is expanded to `[1, 0, 0, 1, x, y]` (identity + translation).
   * - `'matrix3x2' → 'vector2'`: each matrix is collapsed to its `(tx, ty)` translation, discarding scale/rotation.
   * Does nothing when `newType` matches the current `transformType`.
   */
  set transformType(newType: QuadTransformType) {
    setQuadBatchTransformType(this.raw, newType);
  }

  /**
   * Appends a new instance at the end of `target` using vector2 (translation-only) transform,
   * auto-growing capacity via `resizeQuadBatch`. Returns the new instance index.
   * The materialData slot for the appended instance is not set — leave it null or assign after.
   * Fires `onInstanceAppended` when signals are enabled.
   */
  appendInstance(id: number, x: number, y: number): number {
    return appendQuadBatchInstance(this.raw, id, x, y);
  }

  /** Sets `target.data.instanceCount = 0`, keeping allocated capacity. Fires `onCleared` when signals are enabled. */
  clear(): void {
    clearQuadBatch(this.raw);
  }

  /**
   * Deep-copies `source` into a new `QuadBatch` with independent typed arrays and a fresh runtime.
   * The new batch has the same `atlas`, `instanceCount`, `transformType`, and `materialData` (shallow copy),
   * but its `ids`, `transforms` and attribute stream values are cloned typed arrays.
   */
  clone(): QuadBatch {
    return QuadBatch.from(cloneQuadBatch(this.raw));
  }

  /**
   * Removes swap-remove holes by compacting all live instances (`[0, instanceCount)`) to the
   * front of the buffer in index order, skipping entries that have been logically deleted.
   * This is not needed for swap-remove–only callers, but is useful when stable iteration order
   * must be restored after a batch of removals. After compaction, `instanceCount` equals the
   * number of entries whose id is `>= 0`.
   *
   * Note: this function does NOT filter by id; it simply copies all `instanceCount` entries to a
   * fresh contiguous layout. To remove specific entries, call `removeQuadBatchInstance` first, then
   * compact if needed.
   */
  compact(): void {
    compactQuadBatch(this.raw);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeQuadBatchLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Opt-in signals for a `QuadBatch` node. Returns the {@link QuadBatchSignals} group attached to
   * `target`, creating it on the first call. Zero cost until enabled — honors the `enable*` convention.
   * Use `getQuadBatchSignals` to read without creating.
   */
  enableSignals(): QuadBatchSignals {
    return enableQuadBatchSignals(this.raw);
  }

  /**
   * Returns the region id stored at `index`, or -1 when `index` is out of range.
   * Bounds-checked against `instanceCount`.
   */
  getInstanceId(index: number): number {
    return getQuadBatchInstanceId(this.raw, index);
  }

  /**
   * Writes the transform of instance `index` into `out`.
   * For vector2 batches, writes `out.x = tx, out.y = ty` (matrix fields left unchanged).
   * For matrix3x2 batches, writes `out.a/b/c/d/tx/ty`.
   * Returns false and writes nothing when `index` is out of range.
   */
  getInstanceTransform(index: number, out: Vector2 | Vector2Like): boolean {
    return getQuadBatchInstanceTransform(out instanceof Entity ? out.raw : out, this.raw, index);
  }

  hitTestPoint(point: Vector2 | Readonly<Vector2Like>): number {
    return hitTestQuadBatchPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Returns the topmost instance index whose quad polygon contains `(x, y)`, or -1 for a miss.
   *
   * For `vector2` batches this is equivalent to `hitTestQuadBatchPointXY` (axis-aligned quads have
   * no rotation; AABB = exact polygon). For `matrix3x2` batches this performs a true point-in-quad
   * test via the cross-product winding rule, while `hitTestQuadBatchPointXY` uses the AABB of the
   * transformed quad (which over-reports for rotated quads). Use this variant when rotation accuracy
   * matters; it is slightly more expensive than the AABB version.
   */
  hitTestPointExact(point: Vector2 | Readonly<Vector2Like>): number {
    return hitTestQuadBatchPointExact(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * XY variant of `hitTestQuadBatchPointExact`. See that function for details.
   */
  hitTestPointExactXY(x: number, y: number): number {
    return hitTestQuadBatchPointExactXY(this.raw, x, y);
  }

  hitTestPointXY(x: number, y: number): number {
    return hitTestQuadBatchPointXY(this.raw, x, y);
  }

  /**
   * Calls `visitor(index, id, transforms)` for each live instance in order. The `transforms`
   * argument is a `Float32Array` subarray view beginning at instance `index`'s offset with
   * length equal to the transform stride. Allocation-free: no per-call object is created.
   */
  iterateInstances(visitor: (index: number, id: number, transforms: Float32Array) => void): void {
    iterateQuadBatchInstances(this.raw, visitor);
  }

  /**
   * Swap-removes instance `index` with the last instance (O(1)), decrementing `instanceCount`.
   * Does not preserve order — the instance that was at `instanceCount-1` moves to `index`.
   * No-ops when `index` is out of range.
   * Fires `onInstanceRemoved` when signals are enabled.
   */
  removeInstance(index: number): void {
    removeQuadBatchInstance(this.raw, index);
  }

  reserve(capacity: number): void {
    reserveQuadBatch(this.raw, capacity);
  }

  resize(instanceCount: number): void {
    resizeQuadBatch(this.raw, instanceCount);
  }

  /**
   * Writes the vector2 (translation-only) transform and id for instance `index`.
   * No-ops when `index` is out of range (`[0, instanceCount)`).
   * Target must use `transformType === 'vector2'`.
   */
  setInstance(index: number, id: number, x: number, y: number): void {
    setQuadBatchInstance(this.raw, index, id, x, y);
  }

  /**
   * Writes a full 2D affine (matrix3x2) transform and id for instance `index`.
   * No-ops when `index` is out of range (`[0, instanceCount)`).
   * Target must use `transformType === 'matrix3x2'`.
   * Layout: `[a, b, c, d, tx, ty]` — standard column-major 2D affine.
   */
  setInstanceMatrix(
    index: number,
    id: number,
    a: number,
    b: number,
    c: number,
    d: number,
    tx: number,
    ty: number,
  ): void {
    setQuadBatchInstanceMatrix(this.raw, index, id, a, b, c, d, tx, ty);
  }

  /**
   * Writes `count` contiguous transform entries from `source` into the batch starting at `startIndex`.
   * Reads `count * stride` floats from `source` (where stride = `getQuadBatchTransformStride(target.data.transformType)`).
   * No-ops when `startIndex + count` exceeds `instanceCount`.
   * This is the bulk variant of `setQuadBatchInstance`/`setQuadBatchInstanceMatrix`.
   */
  setInstanceRange(startIndex: number, count: number, source: Readonly<Float32Array>): void {
    setQuadBatchInstanceRange(this.raw, startIndex, count, source);
  }

  setInstanceTint(index: number, rgba: number): void {
    setQuadBatchInstanceTint(this.raw, index, rgba);
  }

  setLocalBoundsRectangle(rect: Rectangle | Readonly<RectangleRaw>): void {
    setQuadBatchLocalBoundsRectangle(this.raw, rect instanceof Entity ? rect.raw : rect);
  }
}
