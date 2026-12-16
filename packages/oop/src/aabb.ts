import type {
  Aabb as AabbRaw,
  AabbLike,
  BoundingSphereLike,
  Matrix4Like,
  Vector3 as Vector3Raw,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  cloneAabb,
  containsAabbPoint,
  copyAabb,
  createAabb,
  expandAabbByPoint,
  expandAabbBySphere,
  getAabbCenter,
  getAabbExtents,
  getAabbSize,
  getClosestPointOnAabb,
  intersectAabb,
  isAabbIntersectingAabb,
  isAabbIntersectingSphere,
  setAabb,
  setAabbFromPoints,
  transformAabbByMatrix4,
  unionAabb,
} from '@flighthq/geometry/contract';

import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import { Vector3 } from './vector3.ts';

export class Aabb extends Entity {
  declare readonly raw: AabbRaw;

  constructor(raw: AabbRaw = createAabb()) {
    super(raw);
  }

  /**
   * Creates an axis-aligned bounding box from explicit min/max corner components. With no
   * arguments the box is empty (min = +Infinity, max = -Infinity) so the first point expanded
   * into it sets both corners.
   */
  static create(minX?: number, minY?: number, minZ?: number, maxX?: number, maxY?: number, maxZ?: number): Aabb {
    return new Aabb(createAabb(minX, minY, minZ, maxX, maxY, maxZ));
  }

  static override from(raw: AabbRaw): Aabb {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Aabb(raw);
    if (wrapper instanceof Aabb) return wrapper;
    throw new TypeError('Cannot create Aabb: the entity already has a different wrapper');
  }

  get max(): Vector3 {
    const raw = this.raw.max;
    return Vector3.from(raw);
  }

  set max(value: Vector3 | Vector3Raw) {
    this.raw.max = value instanceof Entity ? value.raw : value;
  }

  get min(): Vector3 {
    const raw = this.raw.min;
    return Vector3.from(raw);
  }

  set min(value: Vector3 | Vector3Raw) {
    this.raw.min = value instanceof Entity ? value.raw : value;
  }

  clone(): Aabb {
    return Aabb.from(cloneAabb(this.raw));
  }

  /**
   * Returns whether a point lies inside (or on the boundary of) an axis-aligned bounding box.
   */
  containsPoint(point: Vector3 | Readonly<Vector3Like>): boolean {
    return containsAabbPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Copies the min and max corners of an axis-aligned bounding box.
   *
   * Safe when `out` aliases `source`.
   */
  copy(out: Aabb = this): Aabb {
    copyAabb(out.raw, this.raw);
    return out;
  }

  /**
   * Grows an axis-aligned bounding box to include a point, writing the result to `out`. When
   * `aabb` is empty (min > max) the first point sets both corners exactly.
   *
   * Safe when `out` aliases `aabb`.
   */
  expandByPoint(point: Vector3 | Readonly<Vector3Like>, out: Aabb = this): Aabb {
    expandAabbByPoint(out.raw, this.raw, point instanceof Entity ? point.raw : point);
    return out;
  }

  /**
   * Grows an axis-aligned bounding box to include a bounding sphere. The sphere is expanded to
   * its AABB first, then unioned with the existing box.
   *
   * Safe when `out` aliases `aabb`.
   */
  expandBySphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>, out: Aabb = this): Aabb {
    expandAabbBySphere(out.raw, this.raw, sphere instanceof Entity ? sphere.raw : sphere);
    return out;
  }

  /**
   * Writes the center point of an axis-aligned bounding box (the midpoint of its corners).
   */
  getCenter(out: Vector3 | Vector3Like): void {
    getAabbCenter(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Writes the point on (or inside) an axis-aligned bounding box closest to `point` — each
   * coordinate is clamped to the box's range on that axis. When `point` is already inside the box
   * the result equals `point`. An empty box (min > max) clamps to the inverted range and yields a
   * degenerate result; callers should guard empties.
   *
   * Safe when `out` aliases `point`.
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnAabb(out instanceof Entity ? out.raw : out, this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Writes the half-extents (half the size along each axis) of an axis-aligned bounding box.
   */
  getExtents(out: Vector3 | Vector3Like): void {
    getAabbExtents(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Writes the full size (extent along each axis) of an axis-aligned bounding box.
   */
  getSize(out: Vector3 | Vector3Like): void {
    getAabbSize(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Writes the intersection (overlap region) of two axis-aligned bounding boxes to `out`.
   * If the boxes do not overlap, `out` is set to an empty box (min > max).
   *
   * Reads all inputs into locals before writing, so it is safe when `out` aliases `a` or `b`.
   */
  intersect(b: Aabb | Readonly<AabbLike>, out: Aabb = this): Aabb {
    intersectAabb(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Returns whether two axis-aligned bounding boxes overlap (share any interior or surface point).
   * An empty box (min > max on any axis) does not intersect anything.
   */
  isIntersectingAabb(b: Aabb | Readonly<AabbLike>): boolean {
    return isAabbIntersectingAabb(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns whether an axis-aligned bounding box overlaps a bounding sphere (Arvo's method:
   * clamp the sphere center to the box, then test distance² ≤ radius²). An empty box (min > max
   * on any axis) or empty sphere (negative radius) does not intersect anything.
   */
  isIntersectingSphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return isAabbIntersectingSphere(this.raw, sphere instanceof Entity ? sphere.raw : sphere);
  }

  /**
   * Sets the min and max corners of an axis-aligned bounding box from explicit components.
   */
  set(minX: number, minY: number, minZ: number, maxX: number, maxY: number, maxZ: number): this {
    setAabb(this.raw, minX, minY, minZ, maxX, maxY, maxZ);
    return this;
  }

  /**
   * Computes the tight axis-aligned bounding box of a set of points. An empty list yields an
   * empty box (min = +Infinity, max = -Infinity).
   */
  setFromPoints(points: Readonly<readonly Readonly<Vector3Like>[]>): this {
    setAabbFromPoints(this.raw, points);
    return this;
  }

  /**
   * Transforms an axis-aligned bounding box by a Matrix4 and writes the tight AABB of the
   * transformed box. Uses the center/extent absolute-value method so the result stays
   * axis-aligned in the destination space.
   *
   * Reads all of `aabb` into locals before writing, so it is safe when `out` aliases `aabb`.
   */
  transformByMatrix4(m: Matrix4 | Readonly<Matrix4Like>, out: Aabb = this): Aabb {
    transformAabbByMatrix4(out.raw, this.raw, m instanceof Entity ? m.raw : m);
    return out;
  }

  /**
   * Writes the union of two axis-aligned bounding boxes — the smallest box enclosing both.
   *
   * Reads both inputs into locals before writing, so it is safe when `out` aliases `a` or `b`.
   */
  union(b: Aabb | Readonly<AabbLike>, out: Aabb = this): Aabb {
    unionAabb(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }
}
