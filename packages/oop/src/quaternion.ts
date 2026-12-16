import type {
  EulerOrder,
  Matrix4Like,
  Quaternion as QuaternionRaw,
  QuaternionLike,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  acquireIdentityQuaternion,
  acquireQuaternion,
  cloneQuaternion,
  conjugateQuaternion,
  copyQuaternion,
  createQuaternion,
  getQuaternionAngleBetween,
  getQuaternionAxisAngle,
  getQuaternionDot,
  getQuaternionEuler,
  inverseQuaternion,
  multiplyQuaternion,
  normalizeQuaternion,
  releaseQuaternion,
  setQuaternion,
  setQuaternionFromAxisAngle,
  setQuaternionFromEuler,
  setQuaternionFromMatrix4,
  setQuaternionFromUnitVectors,
  setQuaternionIdentity,
  setQuaternionLookRotation,
  slerpQuaternion,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Vector3 } from './vector3.ts';

export class Quaternion extends Entity {
  declare readonly raw: QuaternionRaw;

  constructor(raw: QuaternionRaw = createQuaternion()) {
    super(raw);
  }

  static acquire(): Quaternion {
    return Quaternion.from(acquireQuaternion());
  }

  static acquireIdentity(): Quaternion {
    return Quaternion.from(acquireIdentityQuaternion());
  }

  /**
   * Creates a unit quaternion (x, y, z, w) representing a 3D rotation. Handedness is pinned
   * across the 3D suite: right-handed coordinates, CCW front-face, glTF tangent w-sign.
   *
   * Defaults to the identity rotation (0, 0, 0, 1).
   */
  static create(x?: number, y?: number, z?: number, w?: number): Quaternion {
    return new Quaternion(createQuaternion(x, y, z, w));
  }

  static override from(raw: QuaternionRaw): Quaternion {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Quaternion(raw);
    if (wrapper instanceof Quaternion) return wrapper;
    throw new TypeError('Cannot create Quaternion: the entity already has a different wrapper');
  }

  get w(): number {
    return this.raw.w;
  }

  set w(value: number) {
    this.raw.w = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }

  clone(): Quaternion {
    return Quaternion.from(cloneQuaternion(this.raw));
  }

  /**
   * Writes the conjugate of a quaternion, negating the vector part (x, y, z) and
   * leaving the scalar part (w) unchanged. For a unit quaternion the conjugate is
   * also its inverse.
   *
   * Safe when `out` aliases `source`.
   */
  conjugate(out: Quaternion = this): Quaternion {
    conjugateQuaternion(out.raw, this.raw);
    return out;
  }

  /**
   * Copies the x, y, z and w components of a quaternion.
   *
   * Safe when `out` aliases `source`.
   */
  copy(out: Quaternion = this): Quaternion {
    copyQuaternion(out.raw, this.raw);
    return out;
  }

  /**
   * Returns the angle (in radians) between two unit quaternions. Returns 0 for identical
   * rotations and up to π for opposite rotations. Takes the shorter arc.
   */
  getAngleBetween(b: Quaternion | Readonly<QuaternionLike>): number {
    return getQuaternionAngleBetween(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Extracts the rotation axis and angle (radians) from a unit quaternion. Writes the unit axis
   * into `outAxis` and returns the angle in [0, 2π). For the identity quaternion (no rotation),
   * the axis is set to (1, 0, 0) and the angle is 0. Inverse of `setQuaternionFromAxisAngle`.
   */
  getAxisAngle(outAxis: Vector3 | Vector3Like): number {
    return getQuaternionAxisAngle(outAxis instanceof Entity ? outAxis.raw : outAxis, this.raw);
  }

  /**
   * Returns the dot product of two quaternions: sum of component-wise products.
   * Useful for measuring the similarity of two orientations; `|dot| === 1` means identical.
   */
  getDot(b: Quaternion | Readonly<QuaternionLike>): number {
    return getQuaternionDot(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Extracts Euler angles (in radians) from a unit quaternion in the given `order`.
   * Defaults to `'XYZ'`. Writes the result to `out` as (x=angle around X, y=around Y, z=around Z).
   *
   * Note: Euler angles have a gimbal-lock singularity when the middle axis reaches ±90°. At the
   * singularity the decomposition is not unique; this implementation sets the third angle to 0
   * and puts all the rotation into the first angle (a common convention).
   */
  getEuler(out: Vector3 | Vector3Like, order?: EulerOrder): void {
    getQuaternionEuler(out instanceof Entity ? out.raw : out, this.raw, order);
  }

  /**
   * Writes the inverse of a quaternion. For unit quaternions this is the same as the conjugate;
   * for non-unit quaternions this divides the conjugate by the squared length.
   * A zero-length quaternion writes the identity rotation (0, 0, 0, 1).
   *
   * Safe when `out` aliases `source`.
   */
  inverse(out: Quaternion = this): Quaternion {
    inverseQuaternion(out.raw, this.raw);
    return out;
  }

  /**
   * Hamilton product of two quaternions: out = a · b. The result represents applying
   * rotation `b` first, then rotation `a`.
   *
   * Safe when `out` aliases `a` and/or `b` (all inputs are read into locals first).
   */
  multiply(b: Quaternion | Readonly<QuaternionLike>, out: Quaternion = this): Quaternion {
    multiplyQuaternion(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Normalizes a quaternion to unit length. A zero-length quaternion is written as the
   * identity rotation (0, 0, 0, 1).
   *
   * Returns the original length. Safe when `out` aliases `source`.
   */
  normalize(out: Quaternion = this): number {
    return normalizeQuaternion(out.raw, this.raw);
  }

  release(): void {
    releaseQuaternion(this.raw);
  }

  /**
   * Sets the quaternion components directly without normalization.
   */
  set(x: number, y: number, z: number, w: number): this {
    setQuaternion(this.raw, x, y, z, w);
    return this;
  }

  /**
   * Builds a quaternion from a rotation `axis` (assumed unit length) and an `angle` in
   * radians. The rotation is right-handed (CCW when looking down the axis toward the origin).
   *
   * Safe when `out` aliases `axis`.
   */
  setFromAxisAngle(axis: Vector3 | Readonly<Vector3Like>, angle: number): this {
    setQuaternionFromAxisAngle(this.raw, axis instanceof Entity ? axis.raw : axis, angle);
    return this;
  }

  /**
   * Builds a quaternion from Euler angles (in radians) applied in the given `order`.
   * Defaults to `'XYZ'` order (intrinsic rotations — each rotation is about the local,
   * rotated axes).
   *
   * Safe when `out` has no aliasing concerns (scalars only).
   */
  setFromEuler(x: number, y: number, z: number, order?: EulerOrder): this {
    setQuaternionFromEuler(this.raw, x, y, z, order);
    return this;
  }

  /**
   * Extracts the rotation of a Matrix4 (upper-left 3×3, assumed orthonormal) into a unit
   * quaternion. Uses the numerically stable trace/largest-diagonal branch.
   */
  setFromMatrix4(source: Matrix4 | Readonly<Matrix4Like>): this {
    setQuaternionFromMatrix4(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Builds the shortest-arc rotation quaternion from unit vector `from` to unit vector `to`.
   *
   * Handles the antiparallel case (from ≈ -to) by choosing an arbitrary perpendicular axis
   * for a 180-degree rotation, so the result is always valid.
   *
   * Safe when `out` aliases `from` or `to`.
   */
  setFromUnitVectors(from: Vector3 | Readonly<Vector3Like>, to: Vector3 | Readonly<Vector3Like>): this {
    setQuaternionFromUnitVectors(
      this.raw,
      from instanceof Entity ? from.raw : from,
      to instanceof Entity ? to.raw : to,
    );
    return this;
  }

  /**
   * Resets a quaternion to the identity rotation (0, 0, 0, 1).
   */
  setIdentity(): this {
    setQuaternionIdentity(this.raw);
    return this;
  }

  /**
   * Builds a "look rotation" quaternion from a `forward` and an `up` direction. Both vectors are
   * assumed unit length. Convention: +Z forward with +Y up = identity quaternion (matches
   * three.js / Unity).
   *
   * Internally computes `right = up × forward`, `correctedUp = forward × right`, and builds the
   * rotation matrix from `[right, correctedUp, forward]` as column vectors.
   *
   * If `up` is parallel to `forward`, an arbitrary perpendicular up direction is chosen so the
   * requested forward direction is preserved. A zero-length `forward` writes the identity.
   *
   * Safe when `out` aliases `forward` or `up`.
   */
  setLookRotation(forward: Vector3 | Readonly<Vector3Like>, up: Vector3 | Readonly<Vector3Like>): this {
    setQuaternionLookRotation(
      this.raw,
      forward instanceof Entity ? forward.raw : forward,
      up instanceof Entity ? up.raw : up,
    );
    return this;
  }

  /**
   * Spherical linear interpolation between two unit quaternions at parameter `t` in [0, 1].
   * Chooses the shorter arc (negating `b` if the dot product is negative) and falls back to
   * normalized linear interpolation when the inputs are nearly collinear.
   *
   * Safe when `out` aliases `a` and/or `b` (all inputs are read into locals first).
   */
  slerp(b: Quaternion | Readonly<QuaternionLike>, t: number, out: Quaternion = this): Quaternion {
    slerpQuaternion(out.raw, this.raw, b instanceof Entity ? b.raw : b, t);
    return out;
  }
}
