import type {
  AabbLike,
  BoundingSphereLike,
  Matrix4Like,
  Obb as ObbRaw,
  ObbLike,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  createObb,
  getClosestPointOnObb,
  isObbIntersectingAabb,
  isObbIntersectingObb,
  isObbIntersectingSphere,
  setObb,
  transformObbByMatrix4,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Vector3 } from './vector3.ts';

export class Obb extends Entity {
  declare readonly raw: ObbRaw;

  constructor(raw: ObbRaw) {
    super(raw);
  }

  /**
   * Creates an oriented bounding box from a center, half-extents, and an orientation quaternion
   * (x, y, z, w). The identity orientation (0, 0, 0, 1) aligns local axes with world axes.
   */
  static create(
    centerX: number,
    centerY: number,
    centerZ: number,
    halfExtentX: number,
    halfExtentY: number,
    halfExtentZ: number,
    orientationX: number,
    orientationY: number,
    orientationZ: number,
    orientationW: number,
  ): Obb {
    return new Obb(
      createObb(
        centerX,
        centerY,
        centerZ,
        halfExtentX,
        halfExtentY,
        halfExtentZ,
        orientationX,
        orientationY,
        orientationZ,
        orientationW,
      ),
    );
  }

  static override from(raw: ObbRaw): Obb {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Obb(raw);
    if (wrapper instanceof Obb) return wrapper;
    throw new TypeError('Cannot create Obb: the entity already has a different wrapper');
  }

  get centerX(): number {
    return this.raw.centerX;
  }

  set centerX(value: number) {
    this.raw.centerX = value;
  }

  get centerY(): number {
    return this.raw.centerY;
  }

  set centerY(value: number) {
    this.raw.centerY = value;
  }

  get centerZ(): number {
    return this.raw.centerZ;
  }

  set centerZ(value: number) {
    this.raw.centerZ = value;
  }

  get halfExtentX(): number {
    return this.raw.halfExtentX;
  }

  set halfExtentX(value: number) {
    this.raw.halfExtentX = value;
  }

  get halfExtentY(): number {
    return this.raw.halfExtentY;
  }

  set halfExtentY(value: number) {
    this.raw.halfExtentY = value;
  }

  get halfExtentZ(): number {
    return this.raw.halfExtentZ;
  }

  set halfExtentZ(value: number) {
    this.raw.halfExtentZ = value;
  }

  get orientationW(): number {
    return this.raw.orientationW;
  }

  set orientationW(value: number) {
    this.raw.orientationW = value;
  }

  get orientationX(): number {
    return this.raw.orientationX;
  }

  set orientationX(value: number) {
    this.raw.orientationX = value;
  }

  get orientationY(): number {
    return this.raw.orientationY;
  }

  set orientationY(value: number) {
    this.raw.orientationY = value;
  }

  get orientationZ(): number {
    return this.raw.orientationZ;
  }

  set orientationZ(value: number) {
    this.raw.orientationZ = value;
  }

  /**
   * Writes the point on (or inside) an oriented bounding box closest to `point`. Each axis
   * independently clamps the point's projection onto that axis to the half-extent range.
   *
   * Safe when `out` aliases `point` (reads all inputs before writing).
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnObb(out instanceof Entity ? out.raw : out, this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Returns whether an oriented bounding box overlaps an axis-aligned bounding box using the
   * Separating Axis Theorem with 15 candidate axes. An empty AABB (min > max on any axis) does
   * not intersect the OBB.
   */
  isIntersectingAabb(aabb: Aabb | Readonly<AabbLike>): boolean {
    return isObbIntersectingAabb(this.raw, aabb instanceof Entity ? aabb.raw : aabb);
  }

  /**
   * Returns whether two oriented bounding boxes overlap using the Separating Axis Theorem with
   * 15 candidate axes (3 face normals per box plus 9 edge cross-products).
   */
  isIntersectingObb(b: Obb | Readonly<ObbLike>): boolean {
    return isObbIntersectingObb(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns whether an oriented bounding box overlaps a bounding sphere. The sphere center is
   * projected into the OBB's local frame and clamped to its half-extents; the test is then a
   * simple distance² ≤ radius² check. An empty sphere (negative radius) does not intersect.
   */
  isIntersectingSphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return isObbIntersectingSphere(this.raw, sphere instanceof Entity ? sphere.raw : sphere);
  }

  /**
   * Sets all fields of an oriented bounding box in place.
   */
  set(
    centerX: number,
    centerY: number,
    centerZ: number,
    halfExtentX: number,
    halfExtentY: number,
    halfExtentZ: number,
    orientationX: number,
    orientationY: number,
    orientationZ: number,
    orientationW: number,
  ): this {
    setObb(
      this.raw,
      centerX,
      centerY,
      centerZ,
      halfExtentX,
      halfExtentY,
      halfExtentZ,
      orientationX,
      orientationY,
      orientationZ,
      orientationW,
    );
    return this;
  }

  /**
   * Transforms an oriented bounding box by a Matrix4. The center is transformed as a point;
   * the orientation is composed with the matrix's rotation; the half-extents are scaled by the
   * column magnitudes of the matrix's linear part.
   *
   * Reads all of `obb` into locals before writing, so it is safe when `out` aliases `obb`.
   */
  transformByMatrix4(m: Matrix4 | Readonly<Matrix4Like>, out: Obb = this): Obb {
    transformObbByMatrix4(out.raw, this.raw, m instanceof Entity ? m.raw : m);
    return out;
  }
}
