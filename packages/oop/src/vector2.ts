import type { Vector2 as Vector2Raw, Vector2Like, Vector3Like } from '@flighthq/geometry/contract';
import {
  acquireEmptyVector2,
  acquireVector2,
  addVector2,
  clampVector2,
  cloneVector2,
  copyVector2,
  createVector2,
  createVector2FromPolar,
  crossVector2,
  divideVector2,
  getVector2Angle,
  getVector2AngleBetween,
  getVector2Distance,
  getVector2DistanceSquared,
  getVector2Dot,
  getVector2Length,
  getVector2LengthSquared,
  interpolateVector2,
  maxVector2,
  minVector2,
  multiplyVector2,
  nearEqualsVector2,
  negateVector2,
  normalizeVector2,
  offsetVector2,
  reflectVector2,
  releaseVector2,
  rotateVector2,
  scaleVector2,
  scaleVector2ToLength,
  setVector2,
  setVector2FromFloat32Array,
  setVector2FromPolar,
  setVector2FromVector3,
  subtractVector2,
  writeVector2ToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector3 } from './vector3.ts';

export class Vector2 extends Entity {
  declare readonly raw: Vector2Raw;

  constructor(raw: Vector2Raw = createVector2()) {
    super(raw);
  }

  static acquire(): Vector2 {
    return Vector2.from(acquireVector2());
  }

  static acquireEmpty(): Vector2 {
    return Vector2.from(acquireEmptyVector2());
  }

  /**
   * The Vector2Like object represents a location in a two-dimensional coordinate
   * system, where _x_ represents the horizontal axis and _y_
   * represents the vertical axis.
   *
   * Invariants:
   *
   * - `length = Math.sqrt(x ** 2 + y ** 2)`
   * - `lengthSquared = x ** 2 + y ** 2`
   *
   * @see Rectangle
   * @see Matrix
   */
  static create(x?: number, y?: number): Vector2 {
    return new Vector2(createVector2(x, y));
  }

  static createFromPolar(length: number, angle: number): Vector2 {
    return Vector2.from(createVector2FromPolar(length, angle));
  }

  static override from(raw: Vector2Raw): Vector2 {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Vector2(raw);
    if (wrapper instanceof Vector2) return wrapper;
    throw new TypeError('Cannot create Vector2: the entity already has a different wrapper');
  }

  /**
   * Returns the signed angle in radians from the positive x-axis to the vector, in the range
   * (−π, π]. Returns 0 for the zero vector.
   */
  get angle(): number {
    return getVector2Angle(this.raw);
  }

  get length(): number {
    return getVector2Length(this.raw);
  }

  get lengthSquared(): number {
    return getVector2LengthSquared(this.raw);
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

  add(b: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    addVector2(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Clamps each component of a Vector2Like independently to [min, max].
   *
   * Safe when `out` aliases `value`, `min`, or `max`.
   */
  clamp(min: Vector2 | Readonly<Vector2Like>, max: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    clampVector2(out.raw, this.raw, min instanceof Entity ? min.raw : min, max instanceof Entity ? max.raw : max);
    return out;
  }

  clone(): Vector2 {
    return Vector2.from(cloneVector2(this.raw));
  }

  copy(out: Vector2 = this): Vector2 {
    copyVector2(out.raw, this.raw);
    return out;
  }

  /**
   * Returns the 2D cross product (wedge product): the z-component of the 3D cross product if both
   * vectors were extended to z = 0. Positive when `b` is counter-clockwise from `a`.
   */
  cross(b: Vector2 | Readonly<Vector2Like>): number {
    return crossVector2(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Component-wise division of two vectors (Hadamard division). Each component of
   * `source` is divided by the corresponding component of `divisor`. Components with a
   * zero divisor produce `0` in the output.
   *
   * Safe when `out` aliases `source` or `divisor`.
   */
  divide(divisor: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    divideVector2(out.raw, this.raw, divisor instanceof Entity ? divisor.raw : divisor);
    return out;
  }

  /**
   * Returns the angle in radians between two vectors. The returned angle is the
   * smallest radian the first Vector2Like object rotates until it aligns with the
   * second Vector2Like object.
   **/
  getAngleBetween(b: Vector2 | Readonly<Vector2Like>): number {
    return getVector2AngleBetween(this.raw, b instanceof Entity ? b.raw : b);
  }

  getDistance(b: Vector2 | Readonly<Vector2Like>): number {
    return getVector2Distance(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns the distance (squared) between two Vector2Like objects.
   *
   * This avoids Math.sqrt for better performance.
   **/
  getDistanceSquared(b: Vector2 | Readonly<Vector2Like>): number {
    return getVector2DistanceSquared(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * If the current Vector2Like object and the one specified as the parameter are unit
   * vertices, this method returns the cosine of the angle between the two vertices.
   * Unit vertices are vertices that point to the same direction but their length is
   * one. They remove the length of the vector as a factor in the result. You can use
   * the `normalize()` method to convert a vector to a unit vector.
   **/
  getDot(b: Vector2 | Readonly<Vector2Like>): number {
    return getVector2Dot(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Linear interpolation between points a and b
   */
  interpolate(b: Vector2 | Readonly<Vector2Like>, t: number, out: Vector2 = this): Vector2 {
    interpolateVector2(out.raw, this.raw, b instanceof Entity ? b.raw : b, t);
    return out;
  }

  /**
   * Writes the per-component maximum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  max(b: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    maxVector2(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Writes the per-component minimum of two vectors.
   *
   * Safe when `out` aliases `a` or `b`.
   */
  min(b: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    minVector2(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Component-wise product of two vectors (Hadamard product).
   *
   * Safe when `out` aliases `a` or `b`.
   */
  multiply(b: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    multiplyVector2(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Compares the elements of the current Vector2Like object with the elements of a
   * specified Vector2Like object to determine whether they are nearly equal.
   *
   * The two Vector2Like objects are nearly equal if the value of all the elements of the two
   * vertices are equal, or the result of the comparison is within the tolerance range.
   **/
  nearEquals(b: Vector2 | Readonly<Vector2Like>, tolerance?: number): boolean {
    return nearEqualsVector2(this.raw, b instanceof Entity ? b.raw : b, tolerance);
  }

  /**
   * Sets the current Vector2Like object to its inverse. The inverse object is also
   * considered the opposite of the original object. The value of the `x` and `y`
   * properties of the current Vector2Like object is changed to -x and -y.
   **/
  negate(out: Vector2 = this): Vector2 {
    negateVector2(out.raw, this.raw);
    return out;
  }

  /**
   * Converts a Vector2Like object to a unit vector by dividing both elements
   * (x, y) by the length of the vector.
   *
   * Returns the original length.
   **/
  normalize(out: Vector2 = this): number {
    return normalizeVector2(out.raw, this.raw);
  }

  offset(dx: number, dy: number, out: Vector2 = this): Vector2 {
    offsetVector2(out.raw, this.raw, dx, dy);
    return out;
  }

  /**
   * Reflects an incident vector about a unit normal. The result is the reflection of
   * `incident` across the line whose normal is `normal`.
   *
   * Formula: out = incident - 2 * dot(incident, normal) * normal
   *
   * Safe when `out` aliases `incident` or `normal`.
   */
  reflect(normal: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    reflectVector2(out.raw, this.raw, normal instanceof Entity ? normal.raw : normal);
    return out;
  }

  release(): void {
    releaseVector2(this.raw);
  }

  /**
   * Rotates a 2D vector by `angle` radians (counter-clockwise). Safe when `out` aliases `source`.
   */
  rotate(angle: number, out: Vector2 = this): Vector2 {
    rotateVector2(out.raw, this.raw, angle);
    return out;
  }

  /**
   * Scales the current Vector2Like object by a scalar, a magnitude. The Vector2Like object's
   * x and y elements are multiplied by the provided scalar number.
   **/
  scale(scalar: number, out: Vector2 = this): Vector2 {
    scaleVector2(out.raw, this.raw, scalar);
    return out;
  }

  scaleToLength(length: number, out: Vector2 = this): Vector2 {
    scaleVector2ToLength(out.raw, this.raw, length);
    return out;
  }

  set(x: number, y: number): this {
    setVector2(this.raw, x, y);
    return this;
  }

  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setVector2FromFloat32Array(this.raw, offset, source);
    return this;
  }

  setFromPolar(length: number, angle: number): this {
    setVector2FromPolar(this.raw, length, angle);
    return this;
  }

  /**
   * Copies the x and y components of a Vector3Like into a Vector2Like, dropping the z component.
   *
   * Safe when `out` aliases the same memory as `source`.
   */
  setFromVector3(source: Vector3 | Readonly<Vector3Like>): this {
    setVector2FromVector3(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  subtract(other: Vector2 | Readonly<Vector2Like>, out: Vector2 = this): Vector2 {
    subtractVector2(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeVector2ToFloat32Array(out, offset, this.raw);
  }
}
