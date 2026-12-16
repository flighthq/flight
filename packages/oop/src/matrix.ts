import type {
  Matrix as MatrixRaw,
  Matrix3Like,
  Matrix4Like,
  MatrixLike,
  RectangleLike,
  Transform2DLike,
  Vector2Like,
  Vector3Like,
} from '@flighthq/geometry/contract';
import {
  acquireIdentityMatrix,
  acquireMatrix,
  cloneMatrix,
  copyMatrix,
  copyMatrixColumnFromVector3,
  copyMatrixColumnToVector3,
  copyMatrixRowFromVector3,
  copyMatrixRowToVector3,
  createGradientTransformMatrix,
  createMatrix,
  createTransformMatrix,
  decomposeMatrixToTransform2D,
  inverseMatrix,
  inverseMatrixTransformPoint,
  inverseMatrixTransformPointXY,
  inverseMatrixTransformVector,
  inverseMatrixTransformVectorXY,
  matrixTransformBounds,
  matrixTransformBoundsVector2,
  matrixTransformPoint,
  matrixTransformPointXY,
  matrixTransformRectangle,
  matrixTransformVector,
  matrixTransformVectorXY,
  multiplyMatrix,
  releaseMatrix,
  rotateMatrix,
  scaleMatrix,
  setGradientTransformMatrix,
  setMatrix,
  setMatrixFromFloat32Array,
  setMatrixFromMatrix3,
  setMatrixFromMatrix4,
  setMatrixIdentity,
  setTransformMatrix,
  translateMatrix,
  translateMatrixByVector,
  translateMatrixByVectorXY,
  writeMatrixToFloat32Array,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Matrix3 } from './matrix3.ts';
import type { Matrix4 } from './matrix4.ts';
import type { Rectangle } from './rectangle.ts';
import type { Transform2D } from './transform2D.ts';
import type { Vector2 } from './vector2.ts';
import type { Vector3 } from './vector3.ts';

export class Matrix extends Entity {
  declare readonly raw: MatrixRaw;

  constructor(raw: MatrixRaw = createMatrix()) {
    super(raw);
  }

  static acquire(): Matrix {
    return Matrix.from(acquireMatrix());
  }

  static acquireIdentity(): Matrix {
    return Matrix.from(acquireIdentityMatrix());
  }

  /**
   * An Matrix object represents two-dimensional coordinate space.
   * It is a 2x3 matrix, with a, b, c, d for a two-dimensional transform,
   * and tx, ty for translation.
   *
   * [ a c tx ]
   * [ b d ty ]
   *
   * @see Vector2
   * @see Vector3
   * @see Rectangle
   */
  static create(a?: number, b?: number, c?: number, d?: number, tx?: number, ty?: number): Matrix {
    return new Matrix(createMatrix(a, b, c, d, tx, ty));
  }

  static createGradientTransform(width: number, height: number, rotation?: number, tx?: number, ty?: number): Matrix {
    return Matrix.from(createGradientTransformMatrix(width, height, rotation, tx, ty));
  }

  static createTransform(scaleX: number, scaleY: number, rotation?: number, tx?: number, ty?: number): Matrix {
    return Matrix.from(createTransformMatrix(scaleX, scaleY, rotation, tx, ty));
  }

  static override from(raw: MatrixRaw): Matrix {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Matrix(raw);
    if (wrapper instanceof Matrix) return wrapper;
    throw new TypeError('Cannot create Matrix: the entity already has a different wrapper');
  }

  get a(): number {
    return this.raw.a;
  }

  set a(value: number) {
    this.raw.a = value;
  }

  get b(): number {
    return this.raw.b;
  }

  set b(value: number) {
    this.raw.b = value;
  }

  get c(): number {
    return this.raw.c;
  }

  set c(value: number) {
    this.raw.c = value;
  }

  get d(): number {
    return this.raw.d;
  }

  set d(value: number) {
    this.raw.d = value;
  }

  get tx(): number {
    return this.raw.tx;
  }

  set tx(value: number) {
    this.raw.tx = value;
  }

  get ty(): number {
    return this.raw.ty;
  }

  set ty(value: number) {
    this.raw.ty = value;
  }

  clone(): Matrix {
    return Matrix.from(cloneMatrix(this.raw));
  }

  copy(out: Matrix = this): Matrix {
    copyMatrix(out.raw, this.raw);
    return out;
  }

  /**
   * Copies a column from a vector. The z component will be ignored (3x2 matrix).
   */
  copyColumnFromVector3(column: number, source: Vector3 | Readonly<Vector3Like>): this {
    copyMatrixColumnFromVector3(this.raw, column, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Copies a column to a vector. The z component will use identity values.
   */
  copyColumnToVector3(column: number, out: Vector3 | Vector3Like): void {
    copyMatrixColumnToVector3(out instanceof Entity ? out.raw : out, column, this.raw);
  }

  /**
   * Copies a row from a vector. The third row (row 2) will be ignored (3x2 matrix).
   */
  copyRowFromVector3(row: number, source: Vector3 | Readonly<Vector3Like>): this {
    copyMatrixRowFromVector3(this.raw, row, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Copies a row to a vector. The third row will use identity values (3x2 matrix).
   */
  copyRowToVector3(row: number, out: Vector3 | Vector3Like): void {
    copyMatrixRowToVector3(out instanceof Entity ? out.raw : out, row, this.raw);
  }

  decomposeToTransform2D(out: Transform2D | Transform2DLike): void {
    decomposeMatrixToTransform2D(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Computes the inverse of a 2D affine matrix and writes it to out. Returns `true` on success.
   * When the matrix is singular (determinant zero, non-invertible) — an expected failure — writes a
   * documented degenerate fill (zeroed linear part, negated translation) and returns `false` as the
   * sentinel.
   *
   * Translation (tx, ty) is applied after the linear transformation (scale/rotation/shear) is inverted.
   */
  inverse(out: Matrix = this): boolean {
    return inverseMatrix(out.raw, this.raw);
  }

  /**
   * Use an inverse of the source matrix to transform
   * a given point, including translation.
   * @see inverseMatrixTransformPointXY
   */
  inverseTransformPoint(point: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    inverseMatrixTransformPoint(
      out instanceof Entity ? out.raw : out,
      this.raw,
      point instanceof Entity ? point.raw : point,
    );
  }

  inverseTransformPointXY(x: number, y: number, out: Vector2 | Vector2Like): void {
    inverseMatrixTransformPointXY(out instanceof Entity ? out.raw : out, this.raw, x, y);
  }

  /**
   * Use an inverse of the source matrix to transform
   * a given point, excluding translation.
   * @see inverseMatrixTransformPointXY
   */
  inverseTransformVector(vector: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    inverseMatrixTransformVector(
      out instanceof Entity ? out.raw : out,
      this.raw,
      vector instanceof Entity ? vector.raw : vector,
    );
  }

  inverseTransformVectorXY(x: number, y: number, out: Vector2 | Vector2Like): void {
    inverseMatrixTransformVectorXY(out instanceof Entity ? out.raw : out, this.raw, x, y);
  }

  /**
   * Multiplies a by b and writes the result to out.
   *
   * out = a * b
   */
  multiply(b: Matrix | Readonly<MatrixLike>, out: Matrix = this): Matrix {
    multiplyMatrix(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  release(): void {
    releaseMatrix(this.raw);
  }

  /**
   * Applies a world-space rotation to the complete 2D affine transform, including its translation.
   *
   * `out = R · source`
   **/
  rotate(theta: number, out: Matrix = this): Matrix {
    rotateMatrix(out.raw, this.raw, theta);
    return out;
  }

  /**
   * Applies a world-space scale to the complete 2D affine transform, including its translation.
   * The _x_ axis is multiplied by `sx`, and the _y_ axis is multiplied by `sy`.
   *
   * `out = S · source`
   **/
  scale(sx: number, sy: number, out: Matrix = this): Matrix {
    scaleMatrix(out.raw, this.raw, sx, sy);
    return out;
  }

  set(a: number, b: number, c: number, d: number, tx: number, ty: number): this {
    setMatrix(this.raw, a, b, c, d, tx, ty);
    return this;
  }

  setFromFloat32Array(offset: number, source: Readonly<Float32Array>): this {
    setMatrixFromFloat32Array(this.raw, offset, source);
    return this;
  }

  setFromMatrix3(source: Matrix3 | Readonly<Matrix3Like>): this {
    setMatrixFromMatrix3(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  setFromMatrix4(source: Matrix4 | Readonly<Matrix4Like>): this {
    setMatrixFromMatrix4(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }

  /**
   * Creates the specific style of matrix expected by the
   * `appendShapeBeginGradientFill()` and `appendShapeLineGradientStyle()`
   * helpers. Width and height are scaled to a `scaleX`/`scaleY`
   * pair and the `tx`/`ty` values are offset by half the width and height.
   **/
  setGradientTransform(width: number, height: number, rotation?: number, tx?: number, ty?: number): this {
    setGradientTransformMatrix(this.raw, width, height, rotation, tx, ty);
    return this;
  }

  /**
   * Sets each matrix property to a value that causes a null
   * transformation. An object transformed by applying an identity matrix
   * will be identical to the original.
   * After calling the `identity()` method, the resulting matrix has the
   * following properties: `a`=1, `b`=0, `c`=0, `d`=1, `tx`=0, `ty`=0.
   **/
  setIdentity(): this {
    setMatrixIdentity(this.raw);
    return this;
  }

  /**
   * Using `setTransform()` lets you obtain the same matrix as
   * if you applied `identity()`, `rotate()`, `scale()`, and
   * `translate()` in succession.
   **/
  setTransform(scaleX: number, scaleY: number, rotation?: number, tx?: number, ty?: number): this {
    setTransformMatrix(this.raw, scaleX, scaleY, rotation, tx, ty);
    return this;
  }

  /**
   * Transforms an axis-aligned bounding box defined by two opposite corners
   * (ax, ay) and (bx, by) into a world-space axis-aligned bounding box.
   *
   * The input points may be in any order (min/max not required).
   *
   * This accounts for translation, rotation, scaling, and skew
   * from the source matrix.
   **/
  transformBounds(ax: number, ay: number, bx: number, by: number, out: Rectangle | RectangleLike): void {
    matrixTransformBounds(out instanceof Entity ? out.raw : out, this.raw, ax, ay, bx, by);
  }

  transformBoundsVector2(
    a: Vector2 | Readonly<Vector2Like>,
    b: Vector2 | Readonly<Vector2Like>,
    out: Rectangle | RectangleLike,
  ): void {
    matrixTransformBoundsVector2(
      out instanceof Entity ? out.raw : out,
      this.raw,
      a instanceof Entity ? a.raw : a,
      b instanceof Entity ? b.raw : b,
    );
  }

  /**
   * Transforms a point using the given matrix.
   * @see matrixTransformPointXY
   */
  transformPoint(point: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    matrixTransformPoint(out instanceof Entity ? out.raw : out, this.raw, point instanceof Entity ? point.raw : point);
  }

  /**
   * Transforms an (x, y) point using the given matrix.
   */
  transformPointXY(x: number, y: number, out: Vector2 | Vector2Like): void {
    matrixTransformPointXY(out instanceof Entity ? out.raw : out, this.raw, x, y);
  }

  /**
   * Applies a point transform to each corner of a rectangle and updates it
   * to the axis-aligned bounding box of the transformed rectangle.
   *
   * This accounts for translation, rotation, scaling, and skew
   * from the given matrix.
   *
   * @see matrixTransformBounds
   * @see matrixTransformBounds
   **/
  transformRectangle(source: Rectangle | Readonly<RectangleLike>, out: Rectangle | RectangleLike): void {
    matrixTransformRectangle(
      out instanceof Entity ? out.raw : out,
      this.raw,
      source instanceof Entity ? source.raw : source,
    );
  }

  /**
   * Given a point in the pretransform coordinate space, returns the
   * coordinates of that point after the transformation occurs. Unlike the
   * standard transformation applied using the `matrixTransformPoint()`
   * method, the `matrixTransformVector()` method's transformation
   * does not consider the translation parameters `tx` and
   * `ty`.
   * @see matrixTransformVectorXY
   **/
  transformVector(vector: Vector2 | Readonly<Vector2Like>, out: Vector2 | Vector2Like): void {
    matrixTransformVector(
      out instanceof Entity ? out.raw : out,
      this.raw,
      vector instanceof Entity ? vector.raw : vector,
    );
  }

  transformVectorXY(x: number, y: number, out: Vector2 | Vector2Like): void {
    matrixTransformVectorXY(out instanceof Entity ? out.raw : out, this.raw, x, y);
  }

  /**
   * Applies a world-space translation along the _x_ and _y_ axes. The delta is added directly to
   * the existing translation, independently of the source basis.
   *
   * `out = T · source`
   **/
  translate(dx: number, dy: number, out: Matrix = this): Matrix {
    translateMatrix(out.raw, this.raw, dx, dy);
    return out;
  }

  /**
   * Transforms a vector, then translates by the result.
   */
  translateByVector(vector: Vector2 | Readonly<Vector2Like>, out: Matrix = this): Matrix {
    translateMatrixByVector(out.raw, this.raw, vector instanceof Entity ? vector.raw : vector);
    return out;
  }

  translateByVectorXY(x: number, y: number, out: Matrix = this): Matrix {
    translateMatrixByVectorXY(out.raw, this.raw, x, y);
    return out;
  }

  writeToFloat32Array(offset: number, out: Float32Array): void {
    writeMatrixToFloat32Array(out, offset, this.raw);
  }
}
