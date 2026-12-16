import type { Rectangle as RectangleRaw, RectangleLike, Vector2Like } from '@flighthq/geometry/contract';
import {
  acquireEmptyRectangle,
  acquireRectangle,
  cloneRectangle,
  computeRectangleIntersection,
  containsRectanglePoint,
  containsRectanglePointXY,
  copyRectangle,
  createRectangle,
  enclosesRectangle,
  expandRectangleToPoint,
  getRectangleBottom,
  getRectangleBottomRight,
  getRectangleLeft,
  getRectangleMaxX,
  getRectangleMaxY,
  getRectangleMinX,
  getRectangleMinY,
  getRectangleNormalizedBottomRight,
  getRectangleNormalizedTopLeft,
  getRectangleRight,
  getRectangleSize,
  getRectangleTop,
  getRectangleTopLeft,
  inflateRectangle,
  intersectsRectangle,
  isEmptyRectangle,
  isFlippedXRectangle,
  isFlippedYRectangle,
  mergeRectangle,
  normalizeRectangle,
  offsetRectangle,
  offsetRectangleByPoint,
  releaseRectangle,
  setEmptyRectangle,
  setRectangle,
  setRectangleBottom,
  setRectangleBottomRight,
  setRectangleLeft,
  setRectangleRight,
  setRectangleSize,
  setRectangleTop,
  setRectangleTopLeft,
} from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Vector2 } from './vector2.ts';

export class Rectangle extends Entity {
  declare readonly raw: RectangleRaw;

  constructor(raw: RectangleRaw = createRectangle()) {
    super(raw);
  }

  static acquire(): Rectangle {
    return Rectangle.from(acquireRectangle());
  }

  static acquireEmpty(): Rectangle {
    return Rectangle.from(acquireEmptyRectangle());
  }

  static create(x?: number, y?: number, width?: number, height?: number): Rectangle {
    return new Rectangle(createRectangle(x, y, width, height));
  }

  static override from(raw: RectangleRaw): Rectangle {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Rectangle(raw);
    if (wrapper instanceof Rectangle) return wrapper;
    throw new TypeError('Cannot create Rectangle: the entity already has a different wrapper');
  }

  get bottom(): number {
    return getRectangleBottom(this.raw);
  }

  set bottom(value: number) {
    setRectangleBottom(this.raw, value);
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get left(): number {
    return getRectangleLeft(this.raw);
  }

  set left(value: number) {
    setRectangleLeft(this.raw, value);
  }

  get maxX(): number {
    return getRectangleMaxX(this.raw);
  }

  get maxY(): number {
    return getRectangleMaxY(this.raw);
  }

  get minX(): number {
    return getRectangleMinX(this.raw);
  }

  get minY(): number {
    return getRectangleMinY(this.raw);
  }

  get right(): number {
    return getRectangleRight(this.raw);
  }

  set right(value: number) {
    setRectangleRight(this.raw, value);
  }

  get top(): number {
    return getRectangleTop(this.raw);
  }

  set top(value: number) {
    setRectangleTop(this.raw, value);
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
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

  clone(): Rectangle {
    return Rectangle.from(cloneRectangle(this.raw));
  }

  computeIntersection(b: Rectangle | Readonly<RectangleLike>, out: Rectangle = this): Rectangle {
    computeRectangleIntersection(out.raw, this.raw, b instanceof Entity ? b.raw : b);
    return out;
  }

  containsPoint(vector: Vector2 | Readonly<Vector2Like>): boolean {
    return containsRectanglePoint(this.raw, vector instanceof Entity ? vector.raw : vector);
  }

  containsPointXY(x: number, y: number): boolean {
    return containsRectanglePointXY(this.raw, x, y);
  }

  copy(out: Rectangle = this): Rectangle {
    copyRectangle(out.raw, this.raw);
    return out;
  }

  encloses(other: Rectangle | Readonly<RectangleLike>): boolean {
    return enclosesRectangle(this.raw, other instanceof Entity ? other.raw : other);
  }

  expandToPoint(sourceVec2: Vector2 | Readonly<Vector2Like>, out: Rectangle = this): Rectangle {
    expandRectangleToPoint(out.raw, this.raw, sourceVec2 instanceof Entity ? sourceVec2.raw : sourceVec2);
    return out;
  }

  /**
   * Sets a Vector2Like object with bottom-right coordinates
   */
  getBottomRight(out: Vector2 | Vector2Like): void {
    getRectangleBottomRight(out instanceof Entity ? out.raw : out, this.raw);
  }

  getNormalizedBottomRight(out: Vector2 | Vector2Like): void {
    getRectangleNormalizedBottomRight(out instanceof Entity ? out.raw : out, this.raw);
  }

  getNormalizedTopLeft(out: Vector2 | Vector2Like): void {
    getRectangleNormalizedTopLeft(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Sets a Vector2Like object to width and height
   */
  getSize(out: Vector2 | Vector2Like): void {
    getRectangleSize(out instanceof Entity ? out.raw : out, this.raw);
  }

  /**
   * Sets a Vector2Like object with top-left coordinates
   */
  getTopLeft(out: Vector2 | Vector2Like): void {
    getRectangleTopLeft(out instanceof Entity ? out.raw : out, this.raw);
  }

  inflate(dx: number, dy: number, out: Rectangle = this): Rectangle {
    inflateRectangle(out.raw, this.raw, dx, dy);
    return out;
  }

  intersects(b: Rectangle | Readonly<RectangleLike>): boolean {
    return intersectsRectangle(this.raw, b instanceof Entity ? b.raw : b);
  }

  /**
   * Returns true if width or height is 0
   *
   * Note: Negative width or height is considered valid
   */
  isEmpty(): boolean {
    return isEmptyRectangle(this.raw);
  }

  isFlippedX(): boolean {
    return isFlippedXRectangle(this.raw);
  }

  isFlippedY(): boolean {
    return isFlippedYRectangle(this.raw);
  }

  merge(other: Rectangle | Readonly<RectangleLike>, out: Rectangle = this): Rectangle {
    mergeRectangle(out.raw, this.raw, other instanceof Entity ? other.raw : other);
    return out;
  }

  normalize(out: Rectangle = this): Rectangle {
    normalizeRectangle(out.raw, this.raw);
    return out;
  }

  offset(dx: number, dy: number, out: Rectangle = this): Rectangle {
    offsetRectangle(out.raw, this.raw, dx, dy);
    return out;
  }

  offsetByPoint(point: Vector2 | Readonly<Vector2Like>, out: Rectangle = this): Rectangle {
    offsetRectangleByPoint(out.raw, this.raw, point instanceof Entity ? point.raw : point);
    return out;
  }

  release(): void {
    releaseRectangle(this.raw);
  }

  set(x: number, y: number, width: number, height: number): this {
    setRectangle(this.raw, x, y, width, height);
    return this;
  }

  setBottomRight(point: Vector2 | Readonly<Vector2Like>): void {
    setRectangleBottomRight(this.raw, point instanceof Entity ? point.raw : point);
  }

  setEmpty(): this {
    setEmptyRectangle(this.raw);
    return this;
  }

  setSize(size: Vector2 | Readonly<Vector2Like>): this {
    setRectangleSize(this.raw, size instanceof Entity ? size.raw : size);
    return this;
  }

  setTopLeft(point: Vector2 | Readonly<Vector2Like>): this {
    setRectangleTopLeft(this.raw, point instanceof Entity ? point.raw : point);
    return this;
  }
}
