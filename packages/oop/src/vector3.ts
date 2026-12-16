import type {
  Matrix3Like,
  PlaneLike,
  QuaternionLike,
  Vector2Like,
  Vector3 as Vector3Raw,
  Vector3Like,
  Vector4Like,
} from '@flighthq/geometry/contract';
import {
  acquireEmptyVector3,
  acquireVector3,
  addVector3,
  clampVector3,
  cloneVector3,
  copyVector3,
  createVector3,
  createVector3FromSpherical,
  crossVector3,
  divideVector3,
  getVector3AngleBetween,
  getVector3Distance,
  getVector3DistanceSquared,
  getVector3Dot,
  getVector3Length,
  getVector3LengthSquared,
  getVector3Spherical,
  interpolateVector3,
  maxVector3,
  minVector3,
  multiplyVector3,
  nearEqualsVector3,
  negateVector3,
  normalizeVector3,
  offsetVector3,
  projectVector3,
  projectVector3OntoPlane,
  reflectVector3,
  releaseVector3,
  rotateVector3ByQuaternion,
  scaleVector3,
  setVector3,
  setVector3FromFloat32Array,
  setVector3FromSpherical,
  setVector3FromVector4,
  subtractVector3,
  transformVector3ByMatrix3,
  writeVector3ToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix3 } from './matrix3.ts';
import type { Plane } from './plane.ts';
import type { Quaternion } from './quaternion.ts';
import type { Vector2 } from './vector2.ts';
import type { Vector4 } from './vector4.ts';

export class Vector3 extends Entity {
  declare readonly raw: Vector3Raw;

  constructor(raw: Vector3Raw = createVector3()) {
    super(raw);
  }

  static acquire(): Vector3 {
    return Vector3.from(acquireVector3());
  }

  static acquireEmpty(): Vector3 {
    return Vector3.from(acquireEmptyVector3());
  }

  /**
   * The Vector3Like class represents a point or a location in the three-dimensional space using
   * the Cartesian coordinates x, y, and z. As in a two-dimensional space, the `x` property
   * represents the horizontal axis and the `y` property represents the vertical axis. In
   * three-dimensional space, the `z` property represents depth. The value of the `x` property increases as the object moves to the right. The value of the `y` property
   * increases as the object moves down. The `z` property increases as the object moves
   * farther from the point of view. Using perspective projection and scaling, the object is
   * seen to be bigger when near and smaller when farther away from the screen. As in a
   * right-handed three-dimensional coordinate system, the positive z-axis points away from
   * the viewer and the value of the `z` property increases as the object moves away from the
   * viewer's eye. The origin point (0,0,0) of the global space is the upper-left corner of
   * the scene2d.
   *
   * Invariants:
   *
   * - `X_AXIS = new Vector3Like(1, 0, 0);`
   * - `Y_AXIS = new Vector3Like(0, 1, 0);`
   * - `Z_AXIS = new Vector3Like(0, 0, 1);`
   * - `length = Math.sqrt(x ** 2 + y ** 2 + z ** 2);`
   * - `lengthSquared = x ** 2 + y ** 2 + z ** 2;`
   */
  static create(x?: number, y?: number, z?: number): Vector3 {
    return new Vector3(createVector3(x, y, z));
  }

  /**
   * Creates a Vector3 from spherical coordinates (physics convention: radius, inclination θ from
   * +Y axis, azimuth φ from +X axis in the XZ plane).
   *
   * - `theta` is the polar angle measured from the +Y axis (0 = north pole, π = south pole).
   * - `phi` is the azimuthal angle measured from the +X axis in the XZ plane.
   */
  static createFromSpherical(radius: number, theta: number, phi: number): Vector3 {
    return Vector3.from(createVector3FromSpherical(radius, theta, phi));
  }

  static override from(raw: Vector3Raw): Vector3 {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Vector3(raw);
    if (wrapper instanceof Vector3) return wrapper;
    throw new TypeError('Cannot create Vector3: the entity already has a different wrapper');
  }

  /**
   * The length, magnitude, of the current Vector3Like object from the origin (0,0,0) to
   * the object's x, y, and z coordinates. The `w` property is ignored. A unit vector has
   * a length or magnitude of one.
   **/
  get length(): number {
    return getVector3Length(this.raw);
  }

  /**
   * The square of the length of the current Vector3Like object, calculated using the `x`,
   * `y`, and `z` properties. The `w` property is ignored. Use the `lengthSquared()`
   * method whenever possible instead of the slower `Math.sqrt()` method call of the
   * `Vector3Like.length()` method.
   **/
  get lengthSquared(): number {
    return getVector3LengthSquared(this.raw);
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

  /**
   * Adds the x, y and z components of two vector objects
   * and writes to out.
   */
  add(b: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    addVector3(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Clamps each component of a Vector3Like independently to [min, max].
   *
   * Safe when `out` aliases `value`, `min`, or `max`.
   */
  clamp(min: Vector3 | Readonly<Vector3Like>, max: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    clampVector3(out.raw, this.raw, min instanceof Entity ? min.raw : min, max instanceof Entity ? max.raw : max);
    return out;
  }

  clone(): Vector3 {
    return Vector3.from(cloneVector3(this.raw));
  }

  /**
   * Copies the x, y and z components of a vector.
   */
  copy(out: Vector3 = this): Vector3 {
    copyVector3(out.raw, this.raw);
    return out;
  }

  /**
   * Writes a Vector3Like object that is perpendicular (at a right angle) to the
   * current Vector3Like and another Vector3Like object. If the returned Vector3Like object's
   * coordinates are (0,0,0), then the two Vector3Like objects are parallel to each other.
   **/
  cross(other: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    crossVector3(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  /**
   * Component-wise division of two vectors (Hadamard division). Each component of
   * `source` is divided by the corresponding component of `divisor`. Components with a
   * zero divisor produce `0` in the output.
   *
   * Safe when `out` aliases `source` or `divisor`.
   */
  divide(divisor: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    divideVector3(out.raw, this.raw, divisor instanceof Entity ? divisor.raw : divisor);
    return out;
  }

  /**
   * Returns the angle in radians between two vectors. The returned angle is the
   * smallest radian the first Vector3Like object rotates until it aligns with the
   * second Vector3Like object.
   **/
  getAngleBetween(b: Vector3 | Readonly<Vector3Like>): number {
    return getVector3AngleBetween(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns the distance between two Vector3Like objects.
   **/
  getDistance(b: Vector3 | Readonly<Vector3Like>): number {
    return getVector3Distance(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns the distance (squared) between two Vector3Like objects.
   *
   * This avoids Math.sqrt for better performance.
   **/
  getDistanceSquared(b: Vector3 | Readonly<Vector3Like>): number {
    return getVector3DistanceSquared(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * If the current Vector3Like object and the one specified as the parameter are unit
   * vertices, this method returns the cosine of the angle between the two vertices.
   * Unit vertices are vertices that point to the same direction but their length is
   * one. They remove the length of the vector as a factor in the result. You can use
   * the `normalize()` method to convert a vector to a unit vector.
   **/
  getDot(b: Vector3 | Readonly<Vector3Like>): number {
    return getVector3Dot(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Reads the spherical coordinates (radius, theta, phi) from a Vector3Like. Uses the same
   * convention as `setVector3FromSpherical` / `createVector3FromSpherical`:
   * - `theta` is the polar angle from the +Y axis (0 = north pole, π = south pole).
   * - `phi` is the azimuthal angle from the +X axis in the XZ plane.
   *
   * Writes to `out` as (x=radius, y=theta, z=phi).
   */
  getSpherical(out: Vector3 = this): Vector3 {
    getVector3Spherical(out.raw, this.raw);
    return out;
  }

  /**
   * Linear interpolation between two Vector3Like objects at parameter `t` in [0, 1].
   * `t=0` returns `a`; `t=1` returns `b`.
   *
   * Safe when `out` aliases `a` or `b` (all inputs are read into locals first).
   */
  interpolate(b: Vector3 | Readonly<Vector3Like>, t: number, out: Vector3 = this): Vector3 {
    interpolateVector3(out.raw, this.raw, b instanceof Entity ? b.raw : b, t);
    return out;
  }

  /**
   * Writes the per-component maximum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  max(b: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    maxVector3(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Writes the per-component minimum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  min(b: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    minVector3(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Component-wise product of two vectors (Hadamard product).
   *
   * Safe when `out` aliases `a` or `b`.
   */
  multiply(b: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    multiplyVector3(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Compares the elements of the current Vector3Like object with the elements of a
   * specified Vector3Like object to determine whether they are nearly equal.
   *
   * The two Vector3Like objects are nearly equal if the value of all the elements of the two
   * vertices are equal, or the result of the comparison is within the tolerance range.
   **/
  nearEquals(b: Vector3 | Readonly<Vector3Like>, tolerance?: number): boolean {
    return nearEqualsVector3(this.raw, b instanceof Entity ? b.raw : b, tolerance);
  }

  /**
   * Sets the current Vector3Like object to its inverse. The inverse object is also
   * considered the opposite of the original object. The value of the `x`, `y`, and `z`
   * properties of the current Vector3Like object is changed to -x, -y, and -z.
   **/
  negate(out: Vector3 = this): Vector3 {
    negateVector3(out.raw, this.raw);
    return out;
  }

  /**
   * Converts a Vector3Like object to a unit vector by dividing the first three elements
   * (x, y, z) by the length of the vector.
   *
   * Returns the original length.
   **/
  normalize(out: Vector3 = this): number {
    return normalizeVector3(out.raw, this.raw);
  }

  /**
   * Offsets each component of the current Vector3Like object by a scalar per axis.
   **/
  offset(dx: number, dy: number, dz: number, out: Vector3 = this): Vector3 {
    offsetVector3(out.raw, this.raw, dx, dy, dz);
    return out;
  }

  /**
   * Divides the value of the `x` and `y` properties of the current Vector3Like
   * object by the value of its `z` property.
   **/
  project(out: Vector2 | Vector2Like): void {
    projectVector3(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Projects a point onto the plane, writing the closest point on the plane to `out`.
   * Requires the plane normal (a, b, c) to be unit length.
   *
   * Safe when `out` aliases `point`.
   */
  projectOntoPlane(plane: Plane | Readonly<PlaneLike>, out: Vector3 = this): Vector3 {
    projectVector3OntoPlane(out.raw, this.raw, plane instanceof Entity ? plane.raw : plane);
    return out;
  }

  /**
   * Reflects an incident vector about a unit normal. The result is the reflection of
   * `incident` across the plane whose normal is `normal`.
   *
   * Formula: out = incident - 2 * dot(incident, normal) * normal
   *
   * Safe when `out` aliases `incident` or `normal`.
   */
  reflect(normal: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    reflectVector3(out.raw, this.raw, normal instanceof Entity ? normal.raw : normal);
    return out;
  }

  release(): void {
    releaseVector3(this.raw);
  }

  /**
   * Applies a quaternion rotation to a Vector3. Computes q * (0, v) * q^-1 using the
   * sandwich product, which rotates the vector by the quaternion's rotation.
   *
   * Safe when `out` aliases `vector` (all inputs are read into locals first).
   */
  rotateByQuaternion(q: Quaternion | Readonly<QuaternionLike>, out: Vector3 = this): Vector3 {
    rotateVector3ByQuaternion(out.raw, this.raw, q instanceof Entity ? q.raw : q);
    return out;
  }

  /**
   * Scales the current Vector3Like object by a scalar, a magnitude. The Vector3Like object's
   * x, y, and z elements are multiplied by the provided scalar number.
   **/
  scale(scalar: number, out: Vector3 = this): Vector3 {
    scaleVector3(out.raw, this.raw, scalar);
    return out;
  }

  /**
   * Sets the members of Vector3Like to the specified values
   **/
  set(x: number, y: number, z: number): this {
    setVector3(this.raw, x, y, z);
    return this;
  }

  /**
   * Reads a Vector3Like from a Float32Array at an element offset.
   */
  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setVector3FromFloat32Array(this.raw, offset, source);
    return this;
  }

  /**
   * Writes a Vector3Like into spherical coordinates.
   * Uses the physics convention: theta is polar angle from +Y, phi is azimuthal from +X in XZ.
   */
  setFromSpherical(radius: number, theta: number, phi: number): this {
    setVector3FromSpherical(this.raw, radius, theta, phi);
    return this;
  }

  /**
   * Copies the x, y, and z components of a Vector4Like into a Vector3Like, dropping the w component.
   * For perspective-correct results (when w ≠ 1) use projectVector4 instead, which performs the
   * perspective divide.
   *
   * Safe when `out` aliases the same memory as `source`.
   */
  setFromVector4(source: Vector4 | Readonly<Vector4Like>): this {
    setVector3FromVector4(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Subtracts the value of the x, y, and z elements of the current Vector3Like object
   * from the values of the x, y, and z elements of another Vector3Like object.
   **/
  subtract(other: Vector3 | Readonly<Vector3Like>, out: Vector3 = this): Vector3 {
    subtractVector3(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  /**
   * Transforms a Vector3Like by a Matrix3 (column-major storage). Useful for transforming normals by a
   * normal matrix.
   *
   * Safe when `out` aliases `source`.
   */
  transformByMatrix3(matrix: Matrix3 | Readonly<Matrix3Like>, out: Vector3 = this): Vector3 {
    transformVector3ByMatrix3(out.raw, this.raw, matrix instanceof Entity ? matrix.raw : matrix);
    return out;
  }

  /**
   * Writes a Vector3Like into a Float32Array at an element offset.
   */
  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeVector3ToFloat32Array(out, offset, this.raw);
  }
}
