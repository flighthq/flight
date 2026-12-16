import type {
  Matrix3 as Matrix3Raw,
  Matrix3Like,
  Matrix4Like,
  MatrixLike,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  acquireIdentityMatrix3,
  acquireMatrix3,
  cloneMatrix3,
  copyMatrix3,
  copyMatrix3ColumnFromVector3,
  copyMatrix3ColumnToVector3,
  copyMatrix3RowFromVector3,
  copyMatrix3RowToVector3,
  createMatrix3,
  createMatrix3FromValues,
  getMatrix3Determinant,
  getMatrix3Element,
  inverseMatrix3,
  isAffineMatrix3,
  multiplyMatrix3,
  releaseMatrix3,
  rotateMatrix3,
  scaleMatrix3,
  setMatrix3,
  setMatrix3Element,
  setMatrix3FromFloat32Array,
  setMatrix3FromMatrix,
  setMatrix3FromMatrix4,
  setMatrix3Identity,
  setMatrix3NormalFromMatrix4,
  translateMatrix3,
  transposeMatrix3,
  writeMatrix3ToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix } from './matrix.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Vector3 } from './vector3.ts';

export class Matrix3 extends Entity {
  declare readonly raw: Matrix3Raw;

  constructor(raw: Matrix3Raw = createMatrix3()) {
    super(raw);
  }

  static acquire(): Matrix3 {
    return Matrix3.from(acquireMatrix3());
  }

  static acquireIdentity(): Matrix3 {
    return Matrix3.from(acquireIdentityMatrix3());
  }

  /**
   * A 3×3 homogeneous matrix.
   *
   * [ m00 m01 m02 ]
   * [ m10 m11 m12 ]
   * [ m20 m21 m22 ]
   *
   * Storage is column-major: element (row r, column c) lives at m[3 * c + r]. This matches Matrix4 and
   * the GL/GLSL/WGSL uniform ABI, so a Matrix3 uploads through `uniformMatrix3fv(loc, false, m)` with no
   * transpose.
   */
  static create(): Matrix3 {
    return new Matrix3(createMatrix3());
  }

  static createFromValues(
    m00: number,
    m01: number,
    m02: number,
    m10: number,
    m11: number,
    m12: number,
    m20: number,
    m21: number,
    m22: number,
  ): Matrix3 {
    return Matrix3.from(createMatrix3FromValues(m00, m01, m02, m10, m11, m12, m20, m21, m22));
  }

  static override from(raw: Matrix3Raw): Matrix3 {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Matrix3(raw);
    if (wrapper instanceof Matrix3) return wrapper;
    throw new TypeError('Cannot create Matrix3: the entity already has a different wrapper');
  }

  /**
   * Returns the determinant of a 3×3 matrix. The determinant is transpose-invariant, so this flat-index
   * form is independent of row/column-major storage.
   */
  get determinant(): number {
    return getMatrix3Determinant(this.raw);
  }

  get m(): Float32Array {
    return this.raw.m;
  }

  clone(): Matrix3 {
    return Matrix3.from(cloneMatrix3(this.raw));
  }

  copy(out: Matrix3 = this): Matrix3 {
    copyMatrix3(out.raw, this.raw);
    return out;
  }

  copyColumnFromVector3(column: number, source: Vector3 | Readonly<Vector3Like>): this {
    copyMatrix3ColumnFromVector3(this.raw, column, source instanceof Entity ? source.raw : source);
    return this;
  }

  copyColumnToVector3(column: number, out: Vector3 | Vector3Like): void {
    copyMatrix3ColumnToVector3(out instanceof Entity ? out.raw : out, column, this.raw);
  }

  copyRowFromVector3(row: number, source: Vector3 | Readonly<Vector3Like>): this {
    copyMatrix3RowFromVector3(this.raw, row, source instanceof Entity ? source.raw : source);
    return this;
  }

  copyRowToVector3(row: number, out: Vector3 | Vector3Like): void {
    copyMatrix3RowToVector3(out instanceof Entity ? out.raw : out, row, this.raw);
  }

  getElement(row: number, column: number): number {
    return getMatrix3Element(this.raw, row, column);
  }

  /**
   * Attempts to invert a 3×3 matrix, writing the result to `out`. Returns `true` on success.
   * When the matrix is singular (determinant zero, non-invertible) — an expected failure — fills
   * `out` with NaN and returns `false` as the documented sentinel, mirroring `inverseMatrix4`.
   */
  inverse(out: Matrix3 = this): boolean {
    return inverseMatrix3(out.raw, this.raw);
  }

  isAffine(): boolean {
    return isAffineMatrix3(this.raw);
  }

  /**
   * out = a * b
   */
  multiply(b: Matrix3 | Readonly<Matrix3Like>, out: Matrix3 = this): Matrix3 {
    multiplyMatrix3(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  release(): void {
    releaseMatrix3(this.raw);
  }

  /**
   * Applies a local-space rotation in the (0,1) plane. The translation column is preserved.
   *
   * `out = source · R`
   */
  rotate(theta: number, out: Matrix3 = this): Matrix3 {
    rotateMatrix3(out.raw, this.raw, theta);
    return out;
  }

  /**
   * Applies a local-space scale in the (0,1) plane. The translation column is preserved.
   *
   * `out = source · S`
   */
  scale(sx: number, sy: number, out: Matrix3 = this): Matrix3 {
    scaleMatrix3(out.raw, this.raw, sx, sy);
    return out;
  }

  set(
    m00: number,
    m01: number,
    m02: number,
    m10: number,
    m11: number,
    m12: number,
    m20: number,
    m21: number,
    m22: number,
  ): this {
    setMatrix3(this.raw, m00, m01, m02, m10, m11, m12, m20, m21, m22);
    return this;
  }

  setElement(row: number, column: number, value: number): this {
    setMatrix3Element(this.raw, row, column, value);
    return this;
  }

  /**
   * Reads a Matrix3 from a Float32Array at an element offset (column-major, 9 floats).
   */
  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setMatrix3FromFloat32Array(this.raw, offset, source);
    return this;
  }

  setFromMatrix(source: Matrix | Readonly<MatrixLike>): this {
    setMatrix3FromMatrix(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  setFromMatrix4(source: Matrix4 | Readonly<Matrix4Like>): this {
    setMatrix3FromMatrix4(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  setIdentity(): this {
    setMatrix3Identity(this.raw);
    return this;
  }

  /**
   * Writes the normal matrix for a Matrix4 model transform: the inverse-transpose of its
   * upper-left 3×3. Transforming normals by this (instead of the model matrix) keeps them
   * perpendicular to surfaces under non-uniform scale and shear.
   *
   * Reads the source through a scratch matrix before writing, so it is safe regardless of how
   * `out` relates to `source`.
   */
  setNormalFromMatrix4(source: Matrix4 | Readonly<Matrix4Like>): this {
    setMatrix3NormalFromMatrix4(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Applies a local-space translation mapped through the source basis.
   *
   * `out = source · T`
   */
  translate(tx: number, ty: number, out: Matrix3 = this): Matrix3 {
    translateMatrix3(out.raw, this.raw, tx, ty);
    return out;
  }

  /**
   * Transposes a 3×3 matrix (swaps rows and columns). Reads each off-diagonal pair into a
   * temporary before writing, so it is safe when `out` aliases `source`. The swapped index pairs
   * (1↔3, 2↔6, 5↔7) are the same in row- or column-major storage.
   */
  transpose(out: Matrix3 = this): Matrix3 {
    transposeMatrix3(out.raw, this.raw);
    return out;
  }

  /**
   * Writes a Matrix3 into a Float32Array at an element offset (column-major, 9 floats).
   */
  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeMatrix3ToFloat32Array(out, offset, this.raw);
  }
}
