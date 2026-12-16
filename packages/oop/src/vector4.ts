import type { Vector3Like, Vector4 as Vector4Raw, Vector4Like } from '@flighthq/geometry/contract';
import {
  acquireEmptyVector4,
  acquireVector4,
  addVector4,
  clampVector4,
  cloneVector4,
  copyVector4,
  createVector4,
  divideVector4,
  getVector4AngleBetween,
  getVector4Distance,
  getVector4DistanceSquared,
  getVector4Dot,
  getVector4Length,
  getVector4LengthSquared,
  interpolateVector4,
  maxVector4,
  minVector4,
  multiplyVector4,
  nearEqualsVector4,
  negateVector4,
  normalizeVector4,
  offsetVector4,
  projectVector4,
  reflectVector4,
  releaseVector4,
  scaleVector4,
  setVector4,
  setVector4FromFloat32Array,
  setVector4FromVector3,
  subtractVector4,
  writeVector4ToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector3 } from './vector3.ts';

export class Vector4 extends Entity {
  declare readonly raw: Vector4Raw;

  constructor(raw: Vector4Raw = createVector4()) {
    super(raw);
  }

  static acquire(): Vector4 {
    return Vector4.from(acquireVector4());
  }

  static acquireEmpty(): Vector4 {
    return Vector4.from(acquireEmptyVector4());
  }

  /**
   * The Vector4Like class represents a vector or point in four-dimensional space using the
   * Cartesian coordinates x, y, z, and w.
   *
   * In this space, each component represents an independent axis. When Vector4Like is used
   * for three-dimensional graphics or homogeneous coordinates, the x, y, and z components
   * typically represent spatial position, while the w component may be used for perspective
   * projection or other higher-dimensional calculations.
   *
   * Invariants:
   *
   * - `X_AXIS = new Vector4Like(1, 0, 0, 0);`
   * - `Y_AXIS = new Vector4Like(0, 1, 0, 0);`
   * - `Z_AXIS = new Vector4Like(0, 0, 1, 0);`
   * - `W_UNIT = new Vector4Like(0, 0, 0, 1);`
   * - `length = Math.sqrt(x ** 2 + y ** 2 + z ** 2 + w ** 2);`
   * - `lengthSquared = x ** 2 + y ** 2 + z ** 2 + w ** 2;`
   */
  static create(x?: number, y?: number, z?: number, w?: number): Vector4 {
    return new Vector4(createVector4(x, y, z, w));
  }

  static override from(raw: Vector4Raw): Vector4 {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Vector4(raw);
    if (wrapper instanceof Vector4) return wrapper;
    throw new TypeError('Cannot create Vector4: the entity already has a different wrapper');
  }

  /**
   * The length, magnitude, of the current Vector4Like object from the origin (0,0,0) to
   * the object's x, y, z and w coordinates. A unit vector has
   * a length or magnitude of one.
   **/
  get length(): number {
    return getVector4Length(this.raw);
  }

  /**
   * The square of the length of the current Vector4Like object, calculated using the `x`,
   * `y`, `z`, and 'w' properties. Use the `lengthSquared()`
   * method whenever possible instead of the slower `Math.sqrt()` method call of the
   * `Vector4Like.length()` method.
   **/
  get lengthSquared(): number {
    return getVector4LengthSquared(this.raw);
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

  /**
   * Adds the x, y, z and w components of two vector objects
   * and writes to out.
   */
  add(b: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    addVector4(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Clamps each component of a Vector4Like independently to [min, max].
   *
   * Safe when `out` aliases `value`, `min`, or `max`.
   */
  clamp(min: Vector4 | Readonly<Vector4Like>, max: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    clampVector4(out.raw, this.raw, min instanceof Entity ? min.raw : min, max instanceof Entity ? max.raw : max);
    return out;
  }

  clone(): Vector4 {
    return Vector4.from(cloneVector4(this.raw));
  }

  /**
   * Copies the x, y, z and w components of another vector.
   */
  copy(out: Vector4 = this): Vector4 {
    copyVector4(out.raw, this.raw);
    return out;
  }

  /**
   * Component-wise division of two vectors (Hadamard division). Each component of
   * `source` is divided by the corresponding component of `divisor`. Components with a
   * zero divisor produce `0` in the output.
   *
   * Safe when `out` aliases `source` or `divisor`.
   */
  divide(divisor: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    divideVector4(out.raw, this.raw, divisor instanceof Entity ? divisor.raw : divisor);
    return out;
  }

  /**
   * Returns the angle in radians between two vectors. The returned angle is the
   * smallest radian the first Vector4Like object rotates until it aligns with the
   * second Vector4Like object.
   **/
  getAngleBetween(b: Vector4 | Readonly<Vector4Like>): number {
    return getVector4AngleBetween(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns the distance between two Vector4Like objects.
   **/
  getDistance(b: Vector4 | Readonly<Vector4Like>): number {
    return getVector4Distance(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns the distance (squared) between two Vector4Like objects.
   *
   * This avoids Math.sqrt for better performance.
   **/
  getDistanceSquared(b: Vector4 | Readonly<Vector4Like>): number {
    return getVector4DistanceSquared(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * If the current Vector4Like object and the one specified as the parameter are unit
   * vertices, this method returns the cosine of the angle between the two vertices.
   * Unit vertices are vertices that point to the same direction but their length is
   * one. They remove the length of the vector as a factor in the result. You can use
   * the `normalize()` method to convert a vector to a unit vector.
   **/
  getDot(b: Vector4 | Readonly<Vector4Like>): number {
    return getVector4Dot(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Linear interpolation between two Vector4Like objects at parameter `t` in [0, 1].
   * `t=0` returns `a`; `t=1` returns `b`.
   *
   * Safe when `out` aliases `a` or `b` (all inputs are read into locals first).
   */
  interpolate(b: Vector4 | Readonly<Vector4Like>, t: number, out: Vector4 = this): Vector4 {
    interpolateVector4(out.raw, this.raw, b instanceof Entity ? b.raw : b, t);
    return out;
  }

  /**
   * Writes the per-component maximum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  max(b: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    maxVector4(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Writes the per-component minimum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  min(b: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    minVector4(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Component-wise product of two vectors (Hadamard product).
   *
   * Safe when `out` aliases `a` or `b`.
   */
  multiply(b: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    multiplyVector4(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Compares the elements of the current Vector4Like object with the elements of a
   * specified Vector4Like object to determine whether they are nearly equal.
   *
   * The two Vector4Like objects are nearly equal if the value of all the elements of the two
   * vertices are equal, or the result of the comparison is within the tolerance range.
   **/
  nearEquals(b: Vector4 | Readonly<Vector4Like>, tolerance?: number): boolean {
    return nearEqualsVector4(this.raw, b instanceof Entity ? b.raw : b, tolerance);
  }

  /**
   * Sets the current Vector4Like object to its inverse. The inverse object is also
   * considered the opposite of the original object. The value of the `x`, `y`, and `z`
   * properties of the current Vector4Like object is changed to -x, -y, and -z.
   **/
  negate(out: Vector4 = this): Vector4 {
    negateVector4(out.raw, this.raw);
    return out;
  }

  /**
   * Converts a Vector4Like object to a unit vector by dividing all elements
   * (x, y, z and w) by the length of the vector.
   *
   * Returns the original length.
   **/
  normalize(out: Vector4 = this): number {
    return normalizeVector4(out.raw, this.raw);
  }

  /**
   * Offsets each component of the current Vector4Like object by a scalar per axis.
   **/
  offset(dx: number, dy: number, dz: number, dw: number, out: Vector4 = this): Vector4 {
    offsetVector4(out.raw, this.raw, dx, dy, dz, dw);
    return out;
  }

  /**
   * Divides the value of the `x`, `y`, and `z` properties of the current Vector4Like
   * object by the value of its `w` property.
   **/
  project(out: Vector3 | Vector3Like): void {
    projectVector4(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Reflects an incident vector about a unit normal. The result is the reflection of
   * `incident` across the hyperplane whose normal is `normal`.
   *
   * Formula: out = incident - 2 * dot(incident, normal) * normal
   *
   * Safe when `out` aliases `incident` or `normal`.
   */
  reflect(normal: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    reflectVector4(out.raw, this.raw, normal instanceof Entity ? normal.raw : normal);
    return out;
  }

  release(): void {
    releaseVector4(this.raw);
  }

  /**
   * Scales the current Vector4Like object by a scalar, a magnitude. The Vector4Like object's
   * x, y, z and w elements are multiplied by the provided scalar number.
   **/
  scale(scalar: number, out: Vector4 = this): Vector4 {
    scaleVector4(out.raw, this.raw, scalar);
    return out;
  }

  /**
   * Sets the members of Vector4Like to the specified values
   **/
  set(x: number, y: number, z: number, w: number): this {
    setVector4(this.raw, x, y, z, w);
    return this;
  }

  /**
   * Reads a Vector4Like from a Float32Array at an element offset.
   */
  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setVector4FromFloat32Array(this.raw, offset, source);
    return this;
  }

  /**
   * Copies the x, y, and z components of a Vector3Like into a Vector4Like, setting w to the
   * given value (default 0). Use `w = 1` for a position, `w = 0` for a direction.
   *
   * Safe when `out` aliases any part of `source`.
   */
  setFromVector3(source: Vector3 | Readonly<Vector3Like>, w?: number): this {
    setVector4FromVector3(this.raw, source instanceof Entity ? source.raw : source, w);
    return this;
  }

  /**
   * Subtracts the value of the x, y, z and w elements of the current Vector4Like object
   * from the values of the x, y, z and w elements of another Vector4Like object.
   **/
  subtract(other: Vector4 | Readonly<Vector4Like>, out: Vector4 = this): Vector4 {
    subtractVector4(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  /**
   * Writes a Vector4Like into a Float32Array at an element offset.
   */
  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeVector4ToFloat32Array(out, offset, this.raw);
  }
}
