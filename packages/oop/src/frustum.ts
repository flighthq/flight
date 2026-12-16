import type {
  AabbLike,
  BoundingSphereLike,
  Frustum as FrustumRaw,
  Matrix4Like,
  ObbLike,
  Plane as PlaneRaw,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  createFrustum,
  isFrustumContainingPoint,
  isFrustumIntersectingAabb,
  isFrustumIntersectingObb,
  isFrustumIntersectingSphere,
  setFrustumFromMatrix4,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Obb } from './obb.ts';
import { Plane } from './plane.ts';
import type { Vector3 } from './vector3.ts';

export class Frustum extends Entity {
  declare readonly raw: FrustumRaw;

  constructor(raw: FrustumRaw = createFrustum()) {
    super(raw);
  }

  /**
   * Creates a view frustum as six bounding planes, each with an inward-pointing normal. The
   * planes start at zero (a degenerate frustum) and are populated by setFrustumFromMatrix4.
   */
  static create(): Frustum {
    return new Frustum(createFrustum());
  }

  static override from(raw: FrustumRaw): Frustum {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Frustum(raw);
    if (wrapper instanceof Frustum) return wrapper;
    throw new TypeError('Cannot create Frustum: the entity already has a different wrapper');
  }

  get bottom(): Plane {
    const raw = this.raw.bottom;
    return Plane.from(raw);
  }

  set bottom(value: Plane | PlaneRaw) {
    this.raw.bottom = value instanceof Entity ? value.raw : value;
  }

  get far(): Plane {
    const raw = this.raw.far;
    return Plane.from(raw);
  }

  set far(value: Plane | PlaneRaw) {
    this.raw.far = value instanceof Entity ? value.raw : value;
  }

  get left(): Plane {
    const raw = this.raw.left;
    return Plane.from(raw);
  }

  set left(value: Plane | PlaneRaw) {
    this.raw.left = value instanceof Entity ? value.raw : value;
  }

  get near(): Plane {
    const raw = this.raw.near;
    return Plane.from(raw);
  }

  set near(value: Plane | PlaneRaw) {
    this.raw.near = value instanceof Entity ? value.raw : value;
  }

  get right(): Plane {
    const raw = this.raw.right;
    return Plane.from(raw);
  }

  set right(value: Plane | PlaneRaw) {
    this.raw.right = value instanceof Entity ? value.raw : value;
  }

  get top(): Plane {
    const raw = this.raw.top;
    return Plane.from(raw);
  }

  set top(value: Plane | PlaneRaw) {
    this.raw.top = value instanceof Entity ? value.raw : value;
  }

  /**
   * Returns whether a point lies inside the frustum. A point is inside when its signed
   * distance to every plane is non-negative (each normal points inward).
   */
  isContainingPoint(point: Vector3 | Readonly<Vector3Like>): boolean {
    return isFrustumContainingPoint(this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Returns whether an axis-aligned bounding box intersects (or is contained by) the frustum.
   * Uses the conservative positive-vertex test: the box is rejected only when it lies entirely
   * on the outside (negative) side of any single plane. This may report a false positive for
   * boxes straddling a frustum corner but never a false negative. An empty box (min > max on any
   * axis) always returns false.
   */
  isIntersectingAabb(aabb: Aabb | Readonly<AabbLike>): boolean {
    return isFrustumIntersectingAabb(this.raw, aabb instanceof Entity ? aabb.raw : aabb);
  }

  /**
   * Returns whether an oriented bounding box intersects (or is contained by) the frustum.
   * Uses the conservative effective-radius test: for each plane, the OBB's projection onto the
   * plane normal gives an effective radius; the OBB is rejected only when its center lies farther
   * than this radius on the outside of any single plane. May report false positives near frustum
   * corners but never false negatives.
   */
  isIntersectingObb(obb: Obb | Readonly<ObbLike>): boolean {
    return isFrustumIntersectingObb(this.raw, obb instanceof Entity ? obb.raw : obb);
  }

  /**
   * Returns whether a bounding sphere intersects (or is contained by) the frustum. A sphere is
   * rejected only when its signed distance to some plane is less than -radius (entirely on the
   * outside of that plane). An empty sphere (negative radius) always returns false.
   *
   * This may report false positives for spheres near frustum edges but never false negatives.
   */
  isIntersectingSphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>): boolean {
    return isFrustumIntersectingSphere(this.raw, sphere instanceof Entity ? sphere.raw : sphere);
  }

  /**
   * Extracts the six frustum planes from a view-projection Matrix4 (Gribb–Hartmann), each
   * normalized and oriented with an inward-pointing normal. Pass a `view × projection` (or
   * `projection × view`, depending on multiply order) matrix to cull in that space.
   *
   * `out` may be a fresh frustum; the matrix is read-only.
   */
  setFromMatrix4(viewProjection: Matrix4 | Readonly<Matrix4Like>): this {
    setFrustumFromMatrix4(this.raw, viewProjection instanceof Entity ? viewProjection.raw : viewProjection);
    return this;
  }
}
