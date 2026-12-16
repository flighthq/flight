import type { Matrix as MatrixRaw, Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { PathWinding } from '@flighthq/path/contract';
import type { RasterScaleMode } from '@flighthq/scene2d/contract';
import type {
  CapsStyle,
  GradientType,
  InterpolationMethod,
  JointStyle,
  LineScaleMode,
  Shape as ShapeRaw,
  ShapeBoundsExplanation,
  ShapeBoundsMode,
  ShapeCommandToken,
  SpreadMethod,
  TriangleCulling,
} from '@flighthq/shape/contract';
import {
  ShapeKind,
  appendShapeArc,
  appendShapeBeginFill,
  appendShapeBeginGradientFill,
  appendShapeBeginTextureFill,
  appendShapeCircle,
  appendShapeCubicCurveTo,
  appendShapeDrawTriangles,
  appendShapeEllipse,
  appendShapeEllipticalArcTo,
  appendShapeEndFill,
  appendShapeLineGradientStyle,
  appendShapeLineStyle,
  appendShapeLineTextureStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapePath,
  appendShapePolygon,
  appendShapePolyline,
  appendShapeQuadraticCurveTo,
  appendShapeRectangle,
  appendShapeRoundedRectangle,
  appendShapeRoundedRectangleWithCornerRadii,
  appendShapeTangentArcTo,
  clearShapeCommands,
  computeShapeBoundsRectangle,
  computeShapeLocalBoundsRectangle,
  copyShapeCommands,
  createShape,
  explainShapeBounds,
  getShapeBounds,
  getShapeCommandCount,
  isShapeEmpty,
} from '@flighthq/shape/contract';
import type { Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Matrix } from './matrix.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';

export class Shape extends Node2D {
  static {
    registerEntityClass(ShapeKind, Shape);
  }

  declare readonly raw: ShapeRaw;

  constructor(raw: ShapeRaw = createShape()) {
    super(raw);
  }

  static override create(): Shape {
    return new Shape(createShape());
  }

  static override from(raw: ShapeRaw): Shape {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Shape ? (new Class(raw) as Shape) : new Shape(raw);
    }
    if (wrapper instanceof Shape) return wrapper;
    throw new TypeError('Cannot create Shape: the entity already has a different wrapper');
  }

  get commandCount(): number {
    return getShapeCommandCount(this.raw);
  }

  get commands(): ShapeCommandToken[] {
    return this.raw.data.commands;
  }

  set commands(value: ShapeCommandToken[]) {
    this.raw.data.commands = value;
  }

  get rasterScale(): number {
    return this.raw.data.rasterScale;
  }

  set rasterScale(value: number) {
    this.raw.data.rasterScale = value;
  }

  get rasterScaleMode(): RasterScaleMode {
    return this.raw.data.rasterScaleMode;
  }

  set rasterScaleMode(value: RasterScaleMode) {
    this.raw.data.rasterScaleMode = value;
  }

  appendArc(
    centerX: number,
    centerY: number,
    radius: number,
    startAngle: number,
    endAngle: number,
    anticlockwise?: boolean,
  ): void {
    appendShapeArc(this.raw, centerX, centerY, radius, startAngle, endAngle, anticlockwise);
  }

  appendBeginFill(color: number, alpha?: number): void {
    appendShapeBeginFill(this.raw, color, alpha);
  }

  appendBeginGradientFill(
    gradientType: GradientType,
    colors: number[],
    alphas: number[],
    ratios: number[],
    matrix?: Matrix | MatrixRaw | null,
    spreadMethod?: SpreadMethod,
    interpolationMethod?: InterpolationMethod,
    focalPointRatio?: number,
  ): void {
    appendShapeBeginGradientFill(
      this.raw,
      gradientType,
      colors,
      alphas,
      ratios,
      matrix instanceof Entity ? matrix.raw : matrix,
      spreadMethod,
      interpolationMethod,
      focalPointRatio,
    );
  }

  appendBeginTextureFill(texture: Texture, matrix?: Matrix | MatrixRaw | null): void {
    appendShapeBeginTextureFill(this.raw, texture, matrix instanceof Entity ? matrix.raw : matrix);
  }

  appendCircle(centerX: number, centerY: number, radius: number): void {
    appendShapeCircle(this.raw, centerX, centerY, radius);
  }

  appendCubicCurveTo(
    controlX1: number,
    controlY1: number,
    controlX2: number,
    controlY2: number,
    x: number,
    y: number,
  ): void {
    appendShapeCubicCurveTo(this.raw, controlX1, controlY1, controlX2, controlY2, x, y);
  }

  appendDrawTriangles(
    vertices: number[],
    indices?: number[] | null,
    uvtData?: number[] | null,
    culling?: TriangleCulling,
  ): void {
    appendShapeDrawTriangles(this.raw, vertices, indices, uvtData, culling);
  }

  appendEllipse(centerX: number, centerY: number, radiusX: number, radiusY: number): void {
    appendShapeEllipse(this.raw, centerX, centerY, radiusX, radiusY);
  }

  appendEllipticalArcTo(
    radiusX: number,
    radiusY: number,
    xAxisRotation: number,
    largeArc: boolean,
    sweep: boolean,
    x: number,
    y: number,
  ): void {
    appendShapeEllipticalArcTo(this.raw, radiusX, radiusY, xAxisRotation, largeArc, sweep, x, y);
  }

  appendEndFill(): void {
    appendShapeEndFill(this.raw);
  }

  appendLineGradientStyle(
    gradientType: GradientType,
    colors: number[],
    alphas: number[],
    ratios: number[],
    matrix?: Matrix | MatrixRaw | null,
    spreadMethod?: SpreadMethod,
    interpolationMethod?: InterpolationMethod,
    focalPointRatio?: number,
  ): void {
    appendShapeLineGradientStyle(
      this.raw,
      gradientType,
      colors,
      alphas,
      ratios,
      matrix instanceof Entity ? matrix.raw : matrix,
      spreadMethod,
      interpolationMethod,
      focalPointRatio,
    );
  }

  appendLineStyle(
    thickness: number | undefined,
    color: number,
    alpha?: number,
    pixelHinting?: boolean,
    scaleMode?: LineScaleMode,
    caps?: CapsStyle,
    joints?: JointStyle,
    miterLimit?: number,
  ): void {
    appendShapeLineStyle(this.raw, thickness, color, alpha, pixelHinting, scaleMode, caps, joints, miterLimit);
  }

  appendLineTextureStyle(texture: Texture, matrix?: Matrix | MatrixRaw | null): void {
    appendShapeLineTextureStyle(this.raw, texture, matrix instanceof Entity ? matrix.raw : matrix);
  }

  appendLineTo(x: number, y: number): void {
    appendShapeLineTo(this.raw, x, y);
  }

  appendMoveTo(x: number, y: number): void {
    appendShapeMoveTo(this.raw, x, y);
  }

  appendPath(commands: number[], pathData: number[], winding?: PathWinding): void {
    appendShapePath(this.raw, commands, pathData, winding);
  }

  appendPolygon(points: number[]): void {
    appendShapePolygon(this.raw, points);
  }

  appendPolyline(points: number[]): void {
    appendShapePolyline(this.raw, points);
  }

  appendQuadraticCurveTo(controlX: number, controlY: number, x: number, y: number): void {
    appendShapeQuadraticCurveTo(this.raw, controlX, controlY, x, y);
  }

  appendRectangle(x: number, y: number, width: number, height: number): void {
    appendShapeRectangle(this.raw, x, y, width, height);
  }

  appendRoundedRectangle(x: number, y: number, width: number, height: number, radius: number): void {
    appendShapeRoundedRectangle(this.raw, x, y, width, height, radius);
  }

  appendRoundedRectangleWithCornerRadii(
    x: number,
    y: number,
    width: number,
    height: number,
    topLeft: number,
    topRight: number,
    bottomRight: number,
    bottomLeft: number,
  ): void {
    appendShapeRoundedRectangleWithCornerRadii(
      this.raw,
      x,
      y,
      width,
      height,
      topLeft,
      topRight,
      bottomRight,
      bottomLeft,
    );
  }

  appendTangentArcTo(x1: number, y1: number, x2: number, y2: number, radius: number): void {
    appendShapeTangentArcTo(this.raw, x1, y1, x2, y2, radius);
  }

  clearCommands(): void {
    clearShapeCommands(this.raw);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeShapeLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  computeShapeBoundsRectangle(out: Rectangle | RectangleRaw, mode?: ShapeBoundsMode): boolean {
    return computeShapeBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw, mode);
  }

  copyCommands(out: Shape = this): Shape {
    copyShapeCommands(out.raw, this.raw);
    return out;
  }

  explainBounds(mode?: ShapeBoundsMode): ShapeBoundsExplanation {
    return explainShapeBounds(this.raw, mode);
  }

  getBounds(out: Rectangle | RectangleRaw, mode?: ShapeBoundsMode): boolean {
    return getShapeBounds(out instanceof Entity ? out.raw : out, this.raw, mode);
  }

  isEmpty(): boolean {
    return isShapeEmpty(this.raw);
  }
}
