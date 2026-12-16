import type { Plane as PlaneRaw, Vector3Like } from '@flighthq/geometry/contract';
import {
  clonePlane,
  copyPlane,
  createPlane,
  getClosestPointOnPlane,
  getPlaneCoplanarPoint,
  getPlaneSignedDistanceToPoint,
  normalizePlane,
  setPlane,
  setPlaneFromNormalAndPoint,
  setPlaneFromPoints,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector3 } from './vector3.ts';

export class Plane extends Entity {
  declare readonly raw: PlaneRaw;

  constructor(raw: PlaneRaw = createPlane()) {
    super(raw);
  }

  /**
   * Creates a plane in the form a·x + b·y + c·z + d = 0, where (a, b, c) is the plane normal
   * and d is the signed distance from the origin along that normal. Defaults to all zeros (a
   * degenerate plane), populated by the caller or by frustum extraction.
   */
  static create(a?: number, b?: number, c?: number, d?: number): Plane {
    return new Plane(createPlane(a, b, c, d));
  }

  static override from(raw: PlaneRaw): Plane {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Plane(raw);
    if (wrapper instanceof Plane) return wrapper;
    throw new TypeError('Cannot create Plane: the entity already has a different wrapper');
  }

  get a(): number {
    return this.raw.a;
  }

  set a(value: number) {
    this.raw.a = value;
  }

  get b(): number {
    return this.raw.b;
  }

  set b(value: number) {
    this.raw.b = value;
  }

  get c(): number {
    return this.raw.c;
  }

  set c(value: number) {
    this.raw.c = value;
  }

  get d(): number {
    return this.raw.d;
  }

  set d(value: number) {
    this.raw.d = value;
  }

  clone(): Plane {
    return Plane.from(clonePlane(this.raw));
  }

  /**
   * Copies the coefficients of a plane (a, b, c, d).
   *
   * Safe when `out` aliases `source`.
   */
  copy(out: Plane = this): Plane {
    copyPlane(out.raw, this.raw);
    return out;
  }

  /**
   * Writes the point on a plane closest to `point` — `point` projected onto the plane along its
   * normal. Requires the plane normal (a, b, c) to be unit length. This is the closest-point
   * member of the collision-support suite; `projectVector3OntoPlane` performs the identical
   * projection under the projection vocabulary.
   *
   * Safe when `out` aliases `point`.
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnPlane(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  /**
   * Writes the coplanar point on the plane closest to the origin.
   * Requires the plane normal (a, b, c) to be unit length.
   */
  getCoplanarPoint(out: Vector3 | Vector3Like): void {
    getPlaneCoplanarPoint(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Returns the signed distance from a point to a plane. Positive is the side the normal points
   * toward; assumes the plane normal (a, b, c) is unit length.
   */
  getSignedDistanceToPoint(point: Vector3 | Readonly<Vector3Like>): number {
    return getPlaneSignedDistanceToPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Normalizes a plane so its normal (a, b, c) has unit length. The `d` coefficient is scaled
   * proportionally. A degenerate plane (zero-length normal) is written as-is.
   *
   * Safe when `out` aliases `source`.
   */
  normalize(out: Plane = this): Plane {
    normalizePlane(out.raw, this.raw);
    return out;
  }

  /**
   * Sets the coefficients of a plane (a, b, c, d).
   */
  set(a: number, b: number, c: number, d: number): this {
    setPlane(this.raw, a, b, c, d);
    return this;
  }

  /**
   * Builds a plane from a unit normal and a point that lies on the plane.
   */
  setFromNormalAndPoint(normal: Vector3 | Readonly<Vector3Like>, point: Vector3 | Readonly<Vector3Like>): this {
    setPlaneFromNormalAndPoint(
      this.raw,
      normal instanceof Entity ? normal.raw : normal,
      point instanceof Entity ? point.raw : point,
    );
    return this;
  }

  /**
   * Builds a plane from three non-collinear points. The normal direction follows the
   * right-hand rule: counter-clockwise winding when viewed from the positive-normal side.
   *
   * If the points are collinear (degenerate triangle), the plane normal will be zero; use
   * `normalizePlane` to validate after construction if needed.
   *
   * Safe when `out` has no aliasing concerns.
   */
  setFromPoints(
    a: Vector3 | Readonly<Vector3Like>,
    b: Vector3 | Readonly<Vector3Like>,
    c: Vector3 | Readonly<Vector3Like>,
  ): this {
    setPlaneFromPoints(
      this.raw,
      a instanceof Entity ? a.raw : a,
      b instanceof Entity ? b.raw : b,
      c instanceof Entity ? c.raw : c,
    );
    return this;
  }
}
