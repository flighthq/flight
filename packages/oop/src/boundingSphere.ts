import type {
  AabbLike,
  BoundingSphere as BoundingSphereRaw,
  BoundingSphereLike,
  Matrix4Like,
  Vector3 as Vector3Raw,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  cloneBoundingSphere,
  containsBoundingSpherePoint,
  copyBoundingSphere,
  createBoundingSphere,
  getClosestPointOnBoundingSphere,
  isBoundingSphereIntersectingBoundingSphere,
  mergeBoundingSphere,
  setBoundingSphere,
  setBoundingSphereFromAabb,
  transformBoundingSphereByMatrix4,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import { Vector3 } from './vector3.ts';

export class BoundingSphere extends Entity {
  declare readonly raw: BoundingSphereRaw;

  constructor(raw: BoundingSphereRaw = createBoundingSphere()) {
    super(raw);
  }

  /**
   * Creates a bounding sphere from an explicit center and radius. With no arguments the sphere
   * is empty (center at the origin, radius -1).
   */
  static create(centerX?: number, centerY?: number, centerZ?: number, radius?: number): BoundingSphere {
    return new BoundingSphere(createBoundingSphere(centerX, centerY, centerZ, radius));
  }

  static override from(raw: BoundingSphereRaw): BoundingSphere {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BoundingSphere(raw);
    if (wrapper instanceof BoundingSphere) return wrapper;
    throw new TypeError('Cannot create BoundingSphere: the entity already has a different wrapper');
  }

  get center(): Vector3 {
    const raw = this.raw.center;
    return Vector3.from(raw);
  }

  set center(value: Vector3 | Vector3Raw) {
    this.raw.center = value instanceof Entity ? value.raw : value;
  }

  get radius(): number {
    return this.raw.radius;
  }

  set radius(value: number) {
    this.raw.radius = value;
  }

  clone(): BoundingSphere {
    return BoundingSphere.from(cloneBoundingSphere(this.raw));
  }

  /**
   * Returns whether a point lies inside (or on the surface of) a bounding sphere. An empty
   * sphere (negative radius) contains no points.
   */
  containsPoint(point: Vector3 | Readonly<Vector3Like>): boolean {
    return containsBoundingSpherePoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Copies the center and radius of a bounding sphere.
   *
   * Safe when `out` aliases `source`.
   */
  copy(out: BoundingSphere = this): BoundingSphere {
    copyBoundingSphere(out.raw, this.raw);
    return out;
  }

  /**
   * Writes the point on the surface of a bounding sphere closest to `point`: the point projected
   * onto the sphere along the ray from the center. When `point` lies at the center (no defined
   * direction) the sphere center offset by `radius` along +X is written as a stable fallback. An
   * empty sphere (negative radius) writes the sphere center.
   *
   * Reads `point` and the sphere into locals before writing, so it is safe when `out` aliases
   * `point`.
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnBoundingSphere(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  /**
   * Returns whether two bounding spheres overlap (share any interior or surface point).
   * An empty sphere (negative radius) does not intersect anything.
   */
  isIntersectingBoundingSphere(b: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return isBoundingSphereIntersectingBoundingSphere(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Writes the smallest sphere that encloses both `a` and `b`. An empty sphere (negative radius)
   * is treated as having no volume; merging an empty sphere with a non-empty sphere returns the
   * non-empty sphere.
   *
   * Reads all inputs before writing, so it is safe when `out` aliases `a` or `b`.
   */
  merge(b: BoundingSphere | Readonly<BoundingSphereLike>, out: BoundingSphere = this): BoundingSphere {
    mergeBoundingSphere(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Sets the center and radius of a bounding sphere.
   */
  set(centerX: number, centerY: number, centerZ: number, radius: number): this {
    setBoundingSphere(this.raw, centerX, centerY, centerZ, radius);
    return this;
  }

  /**
   * Writes the bounding sphere that tightly encloses an axis-aligned bounding box: its center
   * is the box center and its radius reaches the box corners. An empty box (min > max) yields
   * an empty sphere (negative radius).
   *
   * Reads `aabb` into locals before writing, so it is safe even if `out` shares vector storage.
   */
  setFromAabb(aabb: Aabb | Readonly<AabbLike>): this {
    setBoundingSphereFromAabb(this.raw, aabb instanceof Entity ? aabb.raw : aabb);
    return this;
  }

  /**
   * Transforms a bounding sphere by a Matrix4: its center is transformed as a point and its
   * radius is scaled by the largest axis scale of the matrix's linear part, so the result still
   * encloses the transformed sphere under non-uniform scale.
   *
   * Reads `sphere` into locals before writing, so it is safe when `out` aliases `sphere`.
   */
  transformByMatrix4(m: Matrix4 | Readonly<Matrix4Like>, out: BoundingSphere = this): BoundingSphere {
    transformBoundingSphereByMatrix4(out.raw, this.raw, m instanceof Entity ? m.raw : m);
    return out;
  }
}
