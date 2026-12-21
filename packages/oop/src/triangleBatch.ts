import type { Rectangle as RectangleRaw, Vector2Like } from '@flighthq/geometry/contract';
import type { ShaderAttribute } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';
import type {
  TriangleBatch as TriangleBatchRaw,
  TriangleBatchCulling,
  TriangleBatchData,
  TriangleBatchExplanation,
  TriangleBatchSignals,
} from '@flighthq/trianglebatch/contract';
import {
  TriangleBatchKind,
  clearTriangleBatch,
  clearTriangleBatchColors,
  cloneTriangleBatch,
  computeTriangleBatchLocalBoundsRectangle,
  createTriangleBatch,
  enableTriangleBatchSignals,
  explainTriangleBatch,
  getTriangleBatchIndexCapacity,
  getTriangleBatchSignals,
  getTriangleBatchVertexCapacity,
  hitTestTriangleBatchPoint,
  hitTestTriangleBatchPointXY,
  invalidateTriangleBatch,
  reserveTriangleBatch,
  resizeTriangleBatch,
  setTriangleBatchColorRange,
  setTriangleBatchIndexRange,
  setTriangleBatchPositionRange,
  setTriangleBatchUvRange,
} from '@flighthq/trianglebatch/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';
import type { Vector2 } from './vector2.ts';

export class TriangleBatch extends Node2D {
  static {
    registerEntityClass(TriangleBatchKind, TriangleBatch);
  }

  declare readonly raw: TriangleBatchRaw;

  constructor(raw: TriangleBatchRaw = createTriangleBatch()) {
    super(raw);
  }

  static override create(): TriangleBatch {
    return new TriangleBatch(createTriangleBatch());
  }

  static override from(raw: TriangleBatchRaw): TriangleBatch {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TriangleBatch
        ? (new Class(raw) as TriangleBatch)
        : new TriangleBatch(raw);
    }
    if (wrapper instanceof TriangleBatch) return wrapper;
    throw new TypeError('Cannot create TriangleBatch: the entity already has a different wrapper');
  }

  get attributes(): Record<string, ShaderAttribute> | null | undefined {
    return this.raw.data.attributes;
  }

  set attributes(value: Record<string, ShaderAttribute> | null | undefined) {
    this.raw.data.attributes = value;
  }

  get colors(): Uint32Array | null {
    return this.raw.data.colors;
  }

  set colors(value: Uint32Array | null) {
    this.raw.data.colors = value;
  }

  get culling(): TriangleBatchCulling {
    return this.raw.data.culling;
  }

  set culling(value: TriangleBatchCulling) {
    this.raw.data.culling = value;
  }

  override get data(): TriangleBatchData {
    return this.raw.data;
  }

  override set data(value: TriangleBatchData) {
    this.raw.data = value;
  }

  /** The number of indices `target` holds room for without reallocating. */
  get indexCapacity(): number {
    return getTriangleBatchIndexCapacity(this.raw);
  }

  get indexCount(): number {
    return this.raw.data.indexCount;
  }

  set indexCount(value: number) {
    this.raw.data.indexCount = value;
  }

  get indices(): Uint32Array {
    return this.raw.data.indices;
  }

  set indices(value: Uint32Array) {
    this.raw.data.indices = value;
  }

  get positions(): Float32Array {
    return this.raw.data.positions;
  }

  set positions(value: Float32Array) {
    this.raw.data.positions = value;
  }

  /** Returns the signals attached to `source`, or `null` if not yet enabled. */
  get signals(): TriangleBatchSignals | null {
    return getTriangleBatchSignals(this.raw);
  }

  get texture(): Texture | null {
    return this.raw.data.texture;
  }

  set texture(value: Texture | null) {
    this.raw.data.texture = value;
  }

  get uvs(): Float32Array {
    return this.raw.data.uvs;
  }

  set uvs(value: Float32Array) {
    this.raw.data.uvs = value;
  }

  get version(): number {
    return this.raw.data.version;
  }

  set version(value: number) {
    this.raw.data.version = value;
  }

  /** The number of vertices `target` holds room for without reallocating. */
  get vertexCapacity(): number {
    return getTriangleBatchVertexCapacity(this.raw);
  }

  get vertexCount(): number {
    return this.raw.data.vertexCount;
  }

  set vertexCount(value: number) {
    this.raw.data.vertexCount = value;
  }

  /** Empties `target`, keeping its allocated capacity. Fires `onCleared` when signals are enabled. */
  clear(): void {
    clearTriangleBatch(this.raw);
  }

  /** Drops the per-vertex colors, so every vertex draws opaque white again. */
  clearColors(): void {
    clearTriangleBatchColors(this.raw);
  }

  /**
   * Deep-copies `source` into a new batch with independent arrays and a fresh runtime. The texture is shared,
   * since it is an identity rather than payload.
   */
  clone(): TriangleBatch {
    return TriangleBatch.from(cloneTriangleBatch(this.raw));
  }

  /**
   * Writes the local bounds of every vertex a drawn triangle uses into `out`: whole triangles only, and none
   * that names a vertex past `vertexCount`. An empty batch has empty bounds at the origin. Malformed index data
   * is reported to the installed guard (see `enableTriangleBatchGuards`).
   */
  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeTriangleBatchLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Opt-in signals for a batch: returns the group attached to `target`, creating it on the first call. Zero
   * cost until enabled. Use `getTriangleBatchSignals` to read without creating.
   */
  enableSignals(): TriangleBatchSignals {
    return enableTriangleBatchSignals(this.raw);
  }

  /**
   * Why `source` would not draw every live index, as plain data: indices past the last whole triangle, and
   * indices naming no live vertex. A `complete` batch draws `indexCount / 3` triangles.
   */
  explain(): TriangleBatchExplanation {
    return explainTriangleBatch(this.raw);
  }

  hitTestPoint(point: Vector2 | Readonly<Vector2Like>): number {
    return hitTestTriangleBatchPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Returns the index of the topmost triangle (the last drawn) whose area contains the local point `(x, y)`, or
   * -1 for a miss. Exact: the point is tested against each triangle's edges, edges included, so rotated and
   * sheared triangles hit only inside their own outline. Triangles a renderer would not draw — culled, zero-area
   * or naming a vertex past `vertexCount` — never hit.
   */
  hitTestPointXY(x: number, y: number): number {
    return hitTestTriangleBatchPointXY(this.raw, x, y);
  }

  /**
   * Bumps the batch's payload version and invalidates its local bounds. Flight's own mutators call this; call
   * it yourself after writing the arrays or counts directly, which is the designed path for per-frame deform
   * loops. Fires `onInvalidated` with the new version when signals are enabled.
   */
  override invalidate(): void {
    invalidateTriangleBatch(this.raw);
  }

  /**
   * Grows `target`'s arrays to hold at least `vertexCapacity` vertices and `indexCapacity` indices, keeping
   * their contents. Never shrinks; the payload does not change, so the version does not move.
   */
  reserve(vertexCapacity: number, indexCapacity: number): void {
    reserveTriangleBatch(this.raw, vertexCapacity, indexCapacity);
  }

  /**
   * Sets the live vertex and index counts, growing capacity (doubling) when needed. New vertices start at the
   * origin with UVW (0, 0, 0) and, when colors are on, opaque white; new indices start at 0.
   */
  resize(vertexCount: number, indexCount: number): void {
    resizeTriangleBatch(this.raw, vertexCount, indexCount);
  }

  /**
   * Writes packed 0xRRGGBBAA colors (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`) for vertices
   * `[start, start + colors.length)`, turning per-vertex color on
   * (every other vertex starts opaque white). No-ops when the range leaves `[0, vertexCount)`.
   */
  setColorRange(start: number, colors: Readonly<ArrayLike<number>>): void {
    setTriangleBatchColorRange(this.raw, start, colors);
  }

  /**
   * Writes vertex indices `[start, start + indices.length)`. No-ops when the range leaves `[0, indexCount)`.
   * An index naming no live vertex is kept, and the triangle using it is not drawn.
   */
  setIndexRange(start: number, indices: Readonly<ArrayLike<number>>): void {
    setTriangleBatchIndexRange(this.raw, start, indices);
  }

  /**
   * Writes (x, y) pairs for vertices `[start, start + positions.length / 2)`. No-ops when the range leaves
   * `[0, vertexCount)` or the pairs are uneven.
   */
  setPositionRange(start: number, positions: Readonly<ArrayLike<number>>): void {
    setTriangleBatchPositionRange(this.raw, start, positions);
  }

  /**
   * Writes (u, v, w) triples for vertices `[start, start + uvs.length / 3)`: u and v normalized over the
   * texture view, w the reserved perspective slot (pass 1). No-ops when the range leaves `[0, vertexCount)` or
   * the triples are uneven.
   */
  setUvRange(start: number, uvs: Readonly<ArrayLike<number>>): void {
    setTriangleBatchUvRange(this.raw, start, uvs);
  }
}
