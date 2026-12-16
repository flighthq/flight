import type {
  AabbLike,
  BoundingSphereLike,
  Capsule as CapsuleRaw,
  CapsuleLike,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  createCapsule,
  getClosestPointOnCapsule,
  isCapsuleIntersectingAabb,
  isCapsuleIntersectingCapsule,
  isCapsuleIntersectingSphere,
  setCapsule,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector3 } from './vector3.ts';

export class Capsule extends Entity {
  declare readonly raw: CapsuleRaw;

  constructor(raw: CapsuleRaw) {
    super(raw);
  }

  /**
   * Creates a capsule from a start point, end point, and radius. A negative radius conventionally
   * marks an empty capsule.
   */
  static create(
    startX: number,
    startY: number,
    startZ: number,
    endX: number,
    endY: number,
    endZ: number,
    radius: number,
  ): Capsule {
    return new Capsule(createCapsule(startX, startY, startZ, endX, endY, endZ, radius));
  }

  static override from(raw: CapsuleRaw): Capsule {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Capsule(raw);
    if (wrapper instanceof Capsule) return wrapper;
    throw new TypeError('Cannot create Capsule: the entity already has a different wrapper');
  }

  get endX(): number {
    return this.raw.endX;
  }

  set endX(value: number) {
    this.raw.endX = value;
  }

  get endY(): number {
    return this.raw.endY;
  }

  set endY(value: number) {
    this.raw.endY = value;
  }

  get endZ(): number {
    return this.raw.endZ;
  }

  set endZ(value: number) {
    this.raw.endZ = value;
  }

  get radius(): number {
    return this.raw.radius;
  }

  set radius(value: number) {
    this.raw.radius = value;
  }

  get startX(): number {
    return this.raw.startX;
  }

  set startX(value: number) {
    this.raw.startX = value;
  }

  get startY(): number {
    return this.raw.startY;
  }

  set startY(value: number) {
    this.raw.startY = value;
  }

  get startZ(): number {
    return this.raw.startZ;
  }

  set startZ(value: number) {
    this.raw.startZ = value;
  }

  /**
   * Writes the point on the capsule surface closest to `point`. Projects `point` onto the capsule
   * axis segment, clamps the parameter to [0, 1], then offsets by `radius` toward `point`. A point
   * on the axis is equidistant from a whole ring of surface points; the stable pick is the axis
   * point offset by `radius` along a direction perpendicular to the axis.
   *
   * Safe when `out` aliases `point` (reads all inputs before writing).
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnCapsule(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  /**
   * Returns whether a capsule overlaps an axis-aligned bounding box. Computes the minimum squared
   * distance from the capsule axis-segment to the AABB and tests against radius². An empty
   * capsule (negative radius) or empty AABB (min > max on any axis) does not intersect.
   */
  isIntersectingAabb(aabb: Aabb | Readonly<AabbLike>): boolean {
    return isCapsuleIntersectingAabb(this.raw, aabb instanceof Entity ? aabb.raw : aabb);
  }

  /**
   * Returns whether two capsules overlap (their inflated axis-segments share any point).
   * An empty capsule (negative radius) does not intersect anything.
   */
  isIntersectingCapsule(b: Capsule | Readonly<CapsuleLike>): boolean {
    return isCapsuleIntersectingCapsule(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns whether a capsule overlaps a bounding sphere. An empty capsule (negative radius) or
   * empty sphere (negative radius) does not intersect anything.
   */
  isIntersectingSphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return isCapsuleIntersectingSphere(this.raw, sphere instanceof Entity ? sphere.raw : sphere);
  }

  /**
   * Sets all fields of a capsule in place.
   */
  set(startX: number, startY: number, startZ: number, endX: number, endY: number, endZ: number, radius: number): this {
    setCapsule(this.raw, startX, startY, startZ, endX, endY, endZ, radius);
    return this;
  }
}
