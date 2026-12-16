import type {
  AabbLike,
  BoundingSphereLike,
  CapsuleLike,
  Matrix4Like,
  ObbLike,
  PlaneLike,
  Ray3D as Ray3DRaw,
  Ray3DLike,
  Vector3 as Vector3Raw,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  createRay3D,
  getClosestPointBetweenRay3Ds,
  getClosestPointOnRay3D,
  getRay3DPointAt,
  intersectRay3DAabb,
  intersectRay3DCapsule,
  intersectRay3DObb,
  intersectRay3DPlane,
  intersectRay3DSphere,
  intersectRay3DTriangle,
  setRay3D,
  transformRay3DByMatrix4,
} from '@flighthq/geometry/contract';

import type { Aabb } from './aabb.ts';
import type { BoundingSphere } from './boundingSphere.ts';
import type { Capsule } from './capsule.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Obb } from './obb.ts';
import type { Plane } from './plane.ts';
import { Vector3 } from './vector3.ts';

export class Ray3D extends Entity {
  declare readonly raw: Ray3DRaw;

  constructor(raw: Ray3DRaw = createRay3D()) {
    super(raw);
  }

  static create(
    originX?: number,
    originY?: number,
    originZ?: number,
    directionX?: number,
    directionY?: number,
    directionZ?: number,
  ): Ray3D {
    return new Ray3D(createRay3D(originX, originY, originZ, directionX, directionY, directionZ));
  }

  static override from(raw: Ray3DRaw): Ray3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Ray3D(raw);
    if (wrapper instanceof Ray3D) return wrapper;
    throw new TypeError('Cannot create Ray3D: the entity already has a different wrapper');
  }

  get direction(): Vector3 {
    const raw = this.raw.direction;
    return Vector3.from(raw);
  }

  set direction(value: Vector3 | Vector3Raw) {
    this.raw.direction = value instanceof Entity ? value.raw : value;
  }

  get origin(): Vector3 {
    const raw = this.raw.origin;
    return Vector3.from(raw);
  }

  set origin(value: Vector3 | Vector3Raw) {
    this.raw.origin = value instanceof Entity ? value.raw : value;
  }

  /**
   * Writes the closest pair of points between two rays: `outA` receives the point on ray `a`
   * closest to ray `b`, and `outB` the point on ray `b` closest to ray `a`. Both parameters are
   * clamped to `t >= 0` so the result respects ray (half-line) semantics rather than infinite
   * lines. Parallel rays fall back to projecting `b`'s origin onto ray `a`.
   *
   * Directions need not be normalized. Reads all inputs into locals before writing, so it is safe
   * when `outA`/`outB` alias the ray vectors.
   */
  getClosestPointBetween(
    outA: Vector3 | Vector3Like,
    outB: Vector3 | Vector3Like,
    b: Ray3D | Readonly<Ray3DLike>,
  ): void {
    getClosestPointBetweenRay3Ds(
      outA instanceof Entity ? outA.raw : outA,
      outB instanceof Entity ? outB.raw : outB,
      this.raw,
      b instanceof Entity ? b.raw : b,
    );
  }

  /**
   * Writes the point on a ray closest to `point`: `point` projected onto the ray and clamped to
   * `t >= 0` so it stays in front of the origin. When `point` projects behind the origin the ray
   * origin is written. Direction need not be normalized.
   *
   * Reads all inputs into locals before writing, so it is safe when `out` aliases `point` or a
   * ray vector.
   */
  getClosestPointOn(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    getClosestPointOnRay3D(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  /**
   * Returns the point on a ray at parameter `t`: `origin + t * direction`. Writes the result to
   * `out`. `t` should be >= 0 for points in front of the origin. There is no bounds check on `t`.
   *
   * Safe when `out` aliases `ray.origin` or `ray.direction`.
   */
  getPointAt(t: number, out: Vector3 | Vector3Like): void {
    getRay3DPointAt(out instanceof Entity ? out.raw : out, this.raw, t);
  }

  /**
   * Tests whether a ray intersects an axis-aligned bounding box (slab method).
   *
   * Returns the entry parameter `t` (>= 0) on hit, or `-1` on miss. A ray that starts inside the
   * box returns `t = 0`. Direction components need not be normalized. A single zero direction
   * component is fine — the ray is parallel to that slab, and misses only if it starts outside it —
   * but a direction of zero length is not a ray at all and always returns `-1`. An empty box
   * (min > max on any axis) also always returns `-1`.
   */
  intersectAabb(aabb: Aabb | Readonly<AabbLike>): number {
    return intersectRay3DAabb(this.raw, aabb instanceof Entity ? aabb.raw : aabb);
  }

  /**
   * Tests whether a ray intersects a capsule. Combines an infinite-cylinder slab test (clamped to
   * the capsule axis segment) with hemispherical cap tests at start and end.
   *
   * Returns the entry parameter `t` (>= 0) on hit, or `-1` on miss. A ray starting inside the
   * capsule returns `t = 0`. Direction need not be normalized. An empty capsule (negative radius)
   * always returns `-1`.
   */
  intersectCapsule(capsule: Capsule | Readonly<CapsuleLike>): number {
    return intersectRay3DCapsule(this.raw, capsule instanceof Entity ? capsule.raw : capsule);
  }

  /**
   * Tests whether a ray intersects an oriented bounding box. Transforms the ray into OBB local
   * space, then applies the slab method against the axis-aligned half-extent box.
   *
   * Returns the entry parameter `t` (>= 0) on hit, or `-1` on miss. A ray starting inside the
   * OBB returns `t = 0`. Direction need not be normalized. A direction of zero length is not a
   * ray and always returns `-1`.
   */
  intersectObb(obb: Obb | Readonly<ObbLike>): number {
    return intersectRay3DObb(this.raw, obb instanceof Entity ? obb.raw : obb);
  }

  /**
   * Tests whether a ray intersects a plane.
   *
   * Returns the parameter `t` (>= 0) such that `origin + t * direction` lies on the plane, or
   * `-1` if the ray is parallel to the plane (no intersection) or intersects behind the origin.
   * The plane is given in the form `ax + by + cz + d = 0` with a (not necessarily unit) normal.
   *
   * Direction need not be normalized; `t` is in the same units as `direction`.
   */
  intersectPlane(plane: Plane | Readonly<PlaneLike>): number {
    return intersectRay3DPlane(this.raw, plane instanceof Entity ? plane.raw : plane);
  }

  /**
   * Tests whether a ray intersects a bounding sphere.
   *
   * Returns the parameter `t` of the nearer intersection (>= 0), or `-1` on miss. An empty
   * sphere (radius < 0) always returns `-1`. A ray that starts inside the sphere returns `t = 0`
   * at the entry point (the near intersection is behind the origin; we clamp to `0`).
   *
   * Direction need not be normalized; `t` is in direction units.
   */
  intersectSphere(sphere: BoundingSphere | Readonly<BoundingSphereLike>): number {
    return intersectRay3DSphere(this.raw, sphere instanceof Entity ? sphere.raw : sphere);
  }

  /**
   * Tests whether a ray intersects a triangle using the Möller–Trumbore algorithm.
   *
   * Returns the parameter `t` (>= 0) such that `origin + t * direction` is the hit point, or
   * `-1` on miss (back-face culling is off — both sides are tested). The direction need not be
   * normalized; `t` is in direction units.
   *
   * Also returns `-1` for degenerate triangles (zero area).
   */
  intersectTriangle(
    a: Vector3 | Readonly<Vector3Like>,
    b: Vector3 | Readonly<Vector3Like>,
    c: Vector3 | Readonly<Vector3Like>,
  ): number {
    return intersectRay3DTriangle(
      this.raw,
      a instanceof Entity ? a.raw : a,
      b instanceof Entity ? b.raw : b,
      c instanceof Entity ? c.raw : c,
    );
  }

  set(origin: Vector3 | Readonly<Vector3Like>, direction: Vector3 | Readonly<Vector3Like>): this {
    setRay3D(
      this.raw,
      origin instanceof Entity ? origin.raw : origin,
      direction instanceof Entity ? direction.raw : direction,
    );
    return this;
  }

  /**
   * Transforms a ray by a 4×4 matrix. The origin is transformed as a point (w = 1) and the
   * direction as a vector (w = 0), then re-normalized. Safe when `out` aliases `ray`.
   */
  transformByMatrix4(m: Matrix4 | Readonly<Matrix4Like>, out: Ray3D = this): Ray3D {
    transformRay3DByMatrix4(out.raw, this.raw, m instanceof Entity ? m.raw : m);
    return out;
  }
}
