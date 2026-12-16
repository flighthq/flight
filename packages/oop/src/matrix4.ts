import type {
  Matrix3Like,
  Matrix4 as Matrix4Raw,
  Matrix4Like,
  MatrixLike,
  QuaternionLike,
  Transform3DLike,
  Vector3Like,
  Vector4Like,
} from '@flighthq/geometry/contract';
import {
  acquireIdentityMatrix4,
  acquireMatrix4,
  appendMatrix4,
  appendRotationMatrix4,
  appendScaleMatrix4,
  appendTranslationMatrix4,
  cloneMatrix4,
  composeMatrix4,
  composeMatrix4FromTransform3D,
  copyMatrix4,
  copyMatrix4ColumnFromVector4,
  copyMatrix4ColumnToVector4,
  copyMatrix4RowFromVector4,
  copyMatrix4RowToVector4,
  createMatrix4,
  createMatrix4From2D,
  createMatrix4FromValues,
  createOrthographicMatrix4,
  createPerspectiveMatrix4,
  decomposeMatrix4,
  decomposeMatrix4ToTransform3D,
  getMatrix4Determinant,
  getMatrix4Element,
  getMatrix4Position,
  interpolateMatrix4,
  inverseMatrix4,
  isAffineMatrix4,
  matrix4TransformPoint,
  matrix4TransformVector,
  matrix4TransformVectors,
  multiplyMatrix4,
  prependMatrix4,
  prependRotationMatrix4,
  prependScaleMatrix4,
  prependTranslationMatrix4,
  releaseMatrix4,
  rotateMatrix4,
  scaleMatrix4,
  setMatrix4,
  setMatrix4Element,
  setMatrix4From2D,
  setMatrix4FromFloat32Array,
  setMatrix4FromMatrix,
  setMatrix4FromMatrix3,
  setMatrix4FromQuaternion,
  setMatrix4Identity,
  setMatrix4LookAt,
  setMatrix4Position,
  setOrthographicMatrix4,
  setPerspectiveMatrix4,
  translateMatrix4,
  transposeMatrix4,
  writeMatrix4ToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Matrix3 } from './matrix3.ts';
import type { Quaternion } from './quaternion.ts';
import type { Transform3D } from './transform3D.ts';
import type { Vector3 } from './vector3.ts';
import type { Vector4 } from './vector4.ts';

export class Matrix4 extends Entity {
  declare readonly raw: Matrix4Raw;

  constructor(raw: Matrix4Raw = createMatrix4()) {
    super(raw);
  }

  static acquire(): Matrix4 {
    return Matrix4.from(acquireMatrix4());
  }

  static acquireIdentity(): Matrix4 {
    return Matrix4.from(acquireIdentityMatrix4());
  }

  /**
   * A 4×4 homogeneous matrix.
   *
   * [ m00 m10 m20 m30 ]
   * [ m01 m11 m21 m31 ]
   * [ m02 m12 m22 m32 ]
   * [ m03 m13 m23 m33 ]
   *
   * Storage is column-major (OpenGL-compatible).
   *
   * This matrix assumes column vectors, multiplied on the right:
   * v' = M · v
   */
  static create(): Matrix4 {
    return new Matrix4(createMatrix4());
  }

  /**
   * Creates a matrix using two-dimensional transform values
   **/
  static createFrom2D(a: number, b: number, c: number, d: number, tx?: number, ty?: number): Matrix4 {
    return Matrix4.from(createMatrix4From2D(a, b, c, d, tx, ty));
  }

  static createFromValues(
    m00: number,
    m01: number,
    m02: number,
    m03: number,
    m10: number,
    m11: number,
    m12: number,
    m13: number,
    m20: number,
    m21: number,
    m22: number,
    m23: number,
    m30: number,
    m31: number,
    m32: number,
    m33: number,
  ): Matrix4 {
    return Matrix4.from(
      createMatrix4FromValues(m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33),
    );
  }

  /**
   * Initializes this matrix with values for an orthographic projection, useful in rendering
   **/
  static createOrthographic(
    left: number,
    right: number,
    bottom: number,
    top: number,
    zNear: number,
    zFar: number,
  ): Matrix4 {
    return Matrix4.from(createOrthographicMatrix4(left, right, bottom, top, zNear, zFar));
  }

  /**
   * Creates a perspective projection matrix. `tanHalfFovY` is tan(fovY / 2), not the angle itself.
   */
  static createPerspective(tanHalfFovY: number, aspect: number, zNear: number, zFar: number): Matrix4 {
    return Matrix4.from(createPerspectiveMatrix4(tanHalfFovY, aspect, zNear, zFar));
  }

  static override from(raw: Matrix4Raw): Matrix4 {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Matrix4(raw);
    if (wrapper instanceof Matrix4) return wrapper;
    throw new TypeError('Cannot create Matrix4: the entity already has a different wrapper');
  }

  get determinant(): number {
    return getMatrix4Determinant(this.raw);
  }

  get m(): Float32Array {
    return this.raw.m;
  }

  /**
   * Appends a matrix in world space: `other` applies AFTER everything already in `source`.
   *
   * out = other · source
   */
  append(other: Matrix4 | Readonly<Matrix4Like>, out: Matrix4 = this): Matrix4 {
    appendMatrix4(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  /**
   * Applies a world-space rotation to the current matrix.
   *
   * Rotation is applied after all transformations of source are completed.
   *
   * @param radians rotation angle in radians (the @flighthq/geometry convention — convert a
   * designer-facing degree value with `DEG_TO_RAD` from `@flighthq/math`).
   * @param axis assumed unit length; a longer axis scales the basis instead of rotating it.
   **/
  appendRotation(
    radians: number,
    axis: Vector4 | Readonly<Vector4Like>,
    pivotPoint?: Vector4 | Readonly<Vector4Like>,
    out: Matrix4 = this,
  ): Matrix4 {
    appendRotationMatrix4(
      out.raw,
      this.raw,
      radians,
      axis instanceof Entity ? axis.raw : axis,
      pivotPoint instanceof Entity ? pivotPoint.raw : pivotPoint,
    );
    return out;
  }

  /**
   * Applies a world-space scale value to the source matrix.
   *
   * Scale is applied after all transformations of source are completed.
   **/
  appendScale(xScale: number, yScale: number, zScale: number, out: Matrix4 = this): Matrix4 {
    appendScaleMatrix4(out.raw, this.raw, xScale, yScale, zScale);
    return out;
  }

  /**
   * Applies a world-space translation to source matrix.
   *
   * The new translation values are calculated as:
   *
   *   out.tx = source.tx + x
   *   out.ty = source.ty + y
   *   out.tz = source.tz + z
   *
   * Translation is applied after all transformations of source are completed.
   */
  appendTranslation(x: number, y: number, z: number, out: Matrix4 = this): Matrix4 {
    appendTranslationMatrix4(out.raw, this.raw, x, y, z);
    return out;
  }

  clone(): Matrix4 {
    return Matrix4.from(cloneMatrix4(this.raw));
  }

  /**
   * Composes a transform matrix from a translation, a rotation quaternion and a per-axis
   * scale: out = T · R · S. This is the inverse operation of decomposeMatrix4.
   *
   * `rotation` is assumed to be a unit quaternion. Safe when `out` does not alias any input
   * (the inputs are plain vector/quaternion entities, not the matrix itself).
   */
  compose(
    position: Vector3 | Readonly<Vector3Like>,
    rotation: Quaternion | Readonly<QuaternionLike>,
    scale: Vector3 | Readonly<Vector3Like>,
  ): this {
    composeMatrix4(
      this.raw,
      position instanceof Entity ? position.raw : position,
      rotation instanceof Entity ? rotation.raw : rotation,
      scale instanceof Entity ? scale.raw : scale,
    );
    return this;
  }

  composeFromTransform3D(source: Transform3D | Readonly<Transform3DLike>): this {
    composeMatrix4FromTransform3D(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  copy(out: Matrix4 = this): Matrix4 {
    copyMatrix4(out.raw, this.raw);
    return out;
  }

  /**
  Copies a column of data from a `Vector4Like` instance into the values of the target matrix
   **/
  copyColumnFromVector4(column: number, source: Vector4 | Readonly<Vector4Like>): this {
    copyMatrix4ColumnFromVector4(this.raw, column, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Copies a column of data from the source matrix into a `Vector4Like` instance
   **/
  copyColumnToVector4(column: number, out: Vector4 | Vector4Like): void {
    copyMatrix4ColumnToVector4(out instanceof Entity ? out.raw : out, column, this.raw);
  }

  /**
   * Copies a row of data from a `Vector4Like` instance into the values of the out matrix
   **/
  copyRowFromVector4(row: number, source: Vector4 | Readonly<Vector4Like>): this {
    copyMatrix4RowFromVector4(this.raw, row, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Copies a row of data from the source matrix into a `Vector4Like` instance
   **/
  copyRowToVector4(row: number, out: Vector4 | Vector4Like): void {
    copyMatrix4RowToVector4(out instanceof Entity ? out.raw : out, row, this.raw);
  }

  /**
   * Decomposes a transform matrix into its translation, rotation quaternion and per-axis
   * scale, the inverse of composeMatrix4. Assumes the matrix is a TRS composition (no shear);
   * a negative determinant flips the X scale sign so the extracted rotation stays a proper
   * rotation.
   *
   * Reads the matrix into locals before writing, so it is safe for the outputs to alias
   * fields of unrelated entities; the matrix `m` is read-only.
   */
  decompose(
    outPosition: Vector3 | Vector3Like,
    outRotation: Quaternion | QuaternionLike,
    outScale: Vector3 | Vector3Like,
  ): void {
    decomposeMatrix4(
      outPosition instanceof Entity ? outPosition.raw : outPosition,
      outRotation instanceof Entity ? outRotation.raw : outRotation,
      outScale instanceof Entity ? outScale.raw : outScale,
      this.raw,
    );
  }

  decomposeToTransform3D(out: Transform3D | Transform3DLike): void {
    decomposeMatrix4ToTransform3D(out instanceof Entity ? out.raw : out, this.raw);
  }

  getElement(row: number, column: number): number {
    return getMatrix4Element(this.raw, row, column);
  }

  getPosition(out: Vector3 | Vector3Like): void {
    getMatrix4Position(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Interpolates from one `Matrix4Like` instance to another, given a percentage between the two
   **/
  interpolate(b: Matrix4 | Readonly<Matrix4Like>, t: number, out: Matrix4 = this): Matrix4 {
    interpolateMatrix4(out.raw, this.raw, b instanceof Entity ? b.raw : b, t);
    return out;
  }

  /**
   * Writes the inverse of `source` and returns whether it existed. A matrix whose determinant is
   * within 1e-6 of zero is treated as singular: `out` is filled with NaN and the return is `false`,
   * so an ignored result cannot masquerade as a valid transform. A negative determinant is a mirror,
   * not a failure, and inverts normally.
   **/
  inverse(out: Matrix4 = this): boolean {
    return inverseMatrix4(out.raw, this.raw);
  }

  isAffine(): boolean {
    return isAffineMatrix4(this.raw);
  }

  /**
   * Matrix multiplication
   *
   * out = a * b
   **/
  multiply(b: Matrix4 | Readonly<Matrix4Like>, out: Matrix4 = this): Matrix4 {
    multiplyMatrix4(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  /**
   * Prepends a matrix in local space: `other` applies BEFORE everything already in `source`.
   *
   * out = source · other
   */
  prepend(other: Matrix4 | Readonly<Matrix4Like>, out: Matrix4 = this): Matrix4 {
    prependMatrix4(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  /**
   * Prepends rotation before all local-space transforms.
   *
   * This method first applies the translation (tx, ty, tz) and then applies all the transformations
   * (e.g., rotation, scaling, etc.) from the source matrix.
   *
   * @param radians rotation angle in radians (the @flighthq/geometry convention — convert a
   * designer-facing degree value with `DEG_TO_RAD` from `@flighthq/math`).
   * @param axis assumed unit length; a longer axis scales the basis instead of rotating it.
   **/
  prependRotation(
    radians: number,
    axis: Vector4 | Readonly<Vector4Like>,
    pivotPoint?: Vector4 | Readonly<Vector4Like>,
    out: Matrix4 = this,
  ): Matrix4 {
    prependRotationMatrix4(
      out.raw,
      this.raw,
      radians,
      axis instanceof Entity ? axis.raw : axis,
      pivotPoint instanceof Entity ? pivotPoint.raw : pivotPoint,
    );
    return out;
  }

  /**
   * Prepends scale before all local-space transforms.
   *
   * This method first applies the translation (tx, ty, tz) and then applies all the transformations
   * (e.g., rotation, scaling, etc.) from the source matrix.
   **/
  prependScale(xScale: number, yScale: number, zScale: number, out: Matrix4 = this): Matrix4 {
    prependScaleMatrix4(out.raw, this.raw, xScale, yScale, zScale);
    return out;
  }

  /**
   * Prepends a translation before all local-space transforms: the offset applies BEFORE everything
   * already in `source`, so `source`'s rotation and scale carry it.
   *
   * out = source · T(x, y, z)
   */
  prependTranslation(x: number, y: number, z: number, out: Matrix4 = this): Matrix4 {
    prependTranslationMatrix4(out.raw, this.raw, x, y, z);
    return out;
  }

  release(): void {
    releaseMatrix4(this.raw);
  }

  /**
   * Applies a local-space rotation relative to the matrix's existing orientation.
   *
   * `out = source · R`
   *
   * Translation is preserved.
   *
   * @param axis assumed unit length; a longer axis scales the basis instead of rotating it.
   * @param radians rotation angle in radians (the @flighthq/geometry convention — convert a
   * designer-facing degree value with `DEG_TO_RAD` from `@flighthq/math`).
   */
  rotate(axis: Vector3 | Readonly<Vector3Like>, radians: number, out: Matrix4 = this): Matrix4 {
    rotateMatrix4(out.raw, this.raw, axis instanceof Entity ? axis.raw : axis, radians);
    return out;
  }

  /**
   * Applies a local-space scale relative to the matrix's existing orientation.
   *
   * `out = source · S`
   *
   * Translation is preserved.
   */
  scale(sx: number, sy: number, sz: number, out: Matrix4 = this): Matrix4 {
    scaleMatrix4(out.raw, this.raw, sx, sy, sz);
    return out;
  }

  set(
    m00: number,
    m01: number,
    m02: number,
    m03: number,
    m10: number,
    m11: number,
    m12: number,
    m13: number,
    m20: number,
    m21: number,
    m22: number,
    m23: number,
    m30: number,
    m31: number,
    m32: number,
    m33: number,
  ): this {
    setMatrix4(this.raw, m00, m01, m02, m03, m10, m11, m12, m13, m20, m21, m22, m23, m30, m31, m32, m33);
    return this;
  }

  setElement(row: number, column: number, value: number): this {
    setMatrix4Element(this.raw, row, column, value);
    return this;
  }

  /**
   * Resets the current matrix using two-dimensional transform values
   **/
  setFrom2D(a: number, b: number, c: number, d: number, tx?: number, ty?: number): this {
    setMatrix4From2D(this.raw, a, b, c, d, tx, ty);
    return this;
  }

  /**
   * Reads 16 elements of a column-major Float32Array at `offset` into a Matrix4Like.
   *
   * Mirrors `writeMatrix4ToFloat32Array` and matches the existing vec2/3/4 and Matrix3 bridges.
   */
  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setMatrix4FromFloat32Array(this.raw, offset, source);
    return this;
  }

  setFromMatrix(source: Matrix | Readonly<MatrixLike>): this {
    setMatrix4FromMatrix(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  setFromMatrix3(source: Matrix3 | Readonly<Matrix3Like>): this {
    setMatrix4FromMatrix3(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Writes the rotation described by a unit quaternion into the upper-left 3×3 of an
   * identity matrix (translation cleared, bottom row 0,0,0,1). glTF handedness.
   */
  setFromQuaternion(source: Quaternion | Readonly<QuaternionLike>): this {
    setMatrix4FromQuaternion(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Resets the current matrix using default identity values
   **/
  setIdentity(): this {
    setMatrix4Identity(this.raw);
    return this;
  }

  /**
   * Builds a right-handed look-at view matrix that positions a camera at `eye` looking toward
   * `target`, with `up` defining the camera roll. The forward axis points from eye to target;
   * the resulting matrix transforms world-space points into view space.
   *
   * Degenerate inputs still yield an orthonormal basis: a zero-length view direction (`eye` equals
   * `target`) looks down +Z, and an `up` parallel to the view direction picks an arbitrary roll.
   *
   * Reads all inputs into locals before writing, so it is safe when `out` is unrelated to the
   * vector inputs.
   */
  setLookAt(
    eye: Vector3 | Readonly<Vector3Like>,
    target: Vector3 | Readonly<Vector3Like>,
    up: Vector3 | Readonly<Vector3Like>,
  ): this {
    setMatrix4LookAt(
      this.raw,
      eye instanceof Entity ? eye.raw : eye,
      target instanceof Entity ? target.raw : target,
      up instanceof Entity ? up.raw : up,
    );
    return this;
  }

  /**
   * Initializes a matrix with values for an orthographic projection, useful in rendering
   **/
  setOrthographic(left: number, right: number, bottom: number, top: number, zNear: number, zFar: number): this {
    setOrthographicMatrix4(this.raw, left, right, bottom, top, zNear, zFar);
    return this;
  }

  /**
   * Writes a perspective projection into `out`. `tanHalfFovY` is tan(fovY / 2), not the angle itself.
   */
  setPerspective(tanHalfFovY: number, aspect: number, zNear: number, zFar: number): this {
    setPerspectiveMatrix4(this.raw, tanHalfFovY, aspect, zNear, zFar);
    return this;
  }

  setPosition(source: Vector3 | Readonly<Vector3Like>): this {
    setMatrix4Position(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Transforms a point using this matrix, including the translation of the matrix.
   **/
  transformPoint(point: Vector3 | Readonly<Vector3Like>, out: Vector3 | Vector3Like): void {
    matrix4TransformPoint(out instanceof Entity ? out.raw : out, this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Transforms a `Vector4Like` instance using this matrix.
   **/
  transformVector(vector: Vector4 | Readonly<Vector4Like>, out: Vector4 | Vector4Like): void {
    matrix4TransformVector(
      out instanceof Entity ? out.raw : out,
      this.raw,
      vector instanceof Entity ? vector.raw : vector,
    );
  }

  /**
   * Transforms a series of [x, y, z] triples at once.
   **/
  transformVectors(vectors: Readonly<Float32Array>, out: Float32Array): void {
    matrix4TransformVectors(out, this.raw, vectors);
  }

  /**
   * Applies a local-space translation to the matrix, taking into account the source matrix's rotation and scale.
   *
   * `out = source · T`
   */
  translate(tx: number, ty: number, tz: number, out: Matrix4 = this): Matrix4 {
    translateMatrix4(out.raw, this.raw, tx, ty, tz);
    return out;
  }

  /**
   * Transposes the matrix (swaps rows and columns).
   *
   * Note:
   * - Storage order (column-major) is unchanged
   * - This is a mathematical transpose, not a memory layout conversion
   *
   * Common uses:
   * - Computing inverse-transpose for normals
   * - Switching between row- and column-vector math conventions
   */
  transpose(out: Matrix4 = this): Matrix4 {
    transposeMatrix4(out.raw, this.raw);
    return out;
  }

  /**
   * Writes 16 column-major elements of a Matrix4Like into a Float32Array at `offset`.
   *
   * Mirrors `setMatrix4FromFloat32Array` and the existing vec2/3/4 and Matrix3 bridges.
   */
  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeMatrix4ToFloat32Array(out, offset, this.raw);
  }
}
