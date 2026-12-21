import type { Matrix as MatrixRaw } from '@flighthq/geometry/contract';
import type { PathMorph } from '@flighthq/path/contract';
import type {
  CapsStyle,
  GradientType,
  InterpolationMethod,
  JointStyle,
  LineScaleMode,
  MorphShape as MorphShapeRaw,
  MorphShapeBindingSnapshot,
  MorphShapeColorEndpoint,
  MorphShapeGradientEndpoint as MorphShapeGradientEndpointRaw,
  MorphShapeLineEndpoint,
  MorphShapePaintBinding,
  MorphShapePathBinding,
  SpreadMethod,
} from '@flighthq/shape/contract';
import {
  MorphShapeKind,
  appendMorphShapeBeginFill,
  appendMorphShapeBeginGradientFill,
  appendMorphShapeBeginTextureFill,
  appendMorphShapeLineGradientStyle,
  appendMorphShapeLineStyle,
  appendMorphShapeLineTextureStyle,
  appendMorphShapePath,
  createMorphShape,
  restoreMorphShapePaintBindings,
  restoreMorphShapePathBindings,
  saveMorphShapePaintBindings,
  saveMorphShapePathBindings,
  setMorphShapePrimaryMorph,
  setMorphShapeProgress,
} from '@flighthq/shape/contract';
import type { Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Matrix } from './matrix.ts';
import type { MorphShapeGradientEndpoint } from './morphShapeGradientEndpoint.ts';
import { Path } from './path.ts';
import { Shape } from './shape.ts';

export class MorphShape extends Shape {
  static {
    registerEntityClass(MorphShapeKind, MorphShape);
  }

  declare readonly raw: MorphShapeRaw;

  constructor(raw: MorphShapeRaw) {
    super(raw);
  }

  static createMorphShape(morph: Readonly<PathMorph>): MorphShape {
    return new MorphShape(createMorphShape(morph));
  }

  static override from(raw: MorphShapeRaw): MorphShape {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof MorphShape
        ? (new Class(raw) as MorphShape)
        : new MorphShape(raw);
    }
    if (wrapper instanceof MorphShape) return wrapper;
    throw new TypeError('Cannot create MorphShape: the entity already has a different wrapper');
  }

  get morph(): Readonly<PathMorph> {
    return this.raw.data.morph;
  }

  set morph(value: Readonly<PathMorph>) {
    this.raw.data.morph = value;
  }

  get paintBindings(): MorphShapePaintBinding[] {
    return this.raw.data.paintBindings;
  }

  get path(): Path {
    const raw = this.raw.data.path;
    return Path.from(raw);
  }

  get pathBindings(): MorphShapePathBinding[] {
    return this.raw.data.pathBindings;
  }

  get progress(): number {
    return this.raw.data.progress;
  }

  set progress(progress: number) {
    setMorphShapeProgress(this.raw, progress);
  }

  override appendBeginTextureFill(
    texture: Texture,
    startMatrix?: Matrix | Readonly<MatrixRaw> | null,
    endMatrix?: Matrix | Readonly<MatrixRaw> | null,
  ): void {
    appendMorphShapeBeginTextureFill(
      this.raw,
      texture,
      startMatrix instanceof Entity ? startMatrix.raw : startMatrix,
      endMatrix instanceof Entity ? endMatrix.raw : endMatrix,
    );
  }

  override appendLineTextureStyle(
    texture: Texture,
    startMatrix?: Matrix | Readonly<MatrixRaw> | null,
    endMatrix?: Matrix | Readonly<MatrixRaw> | null,
  ): void {
    appendMorphShapeLineTextureStyle(
      this.raw,
      texture,
      startMatrix instanceof Entity ? startMatrix.raw : startMatrix,
      endMatrix instanceof Entity ? endMatrix.raw : endMatrix,
    );
  }

  appendMorphShapeBeginFill(start: Readonly<MorphShapeColorEndpoint>, end: Readonly<MorphShapeColorEndpoint>): void {
    appendMorphShapeBeginFill(this.raw, start, end);
  }

  appendMorphShapeBeginGradientFill(
    gradientType: GradientType,
    start: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>,
    end: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>,
    spreadMethod?: SpreadMethod,
    interpolationMethod?: InterpolationMethod,
  ): boolean {
    return appendMorphShapeBeginGradientFill(
      this.raw,
      gradientType,
      start instanceof Entity ? start.raw : start,
      end instanceof Entity ? end.raw : end,
      spreadMethod,
      interpolationMethod,
    );
  }

  appendMorphShapeLineGradientStyle(
    gradientType: GradientType,
    start: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>,
    end: MorphShapeGradientEndpoint | Readonly<MorphShapeGradientEndpointRaw>,
    spreadMethod?: SpreadMethod,
    interpolationMethod?: InterpolationMethod,
  ): boolean {
    return appendMorphShapeLineGradientStyle(
      this.raw,
      gradientType,
      start instanceof Entity ? start.raw : start,
      end instanceof Entity ? end.raw : end,
      spreadMethod,
      interpolationMethod,
    );
  }

  appendMorphShapeLineStyle(
    start: Readonly<MorphShapeLineEndpoint>,
    end: Readonly<MorphShapeLineEndpoint>,
    pixelHinting?: boolean,
    scaleMode?: LineScaleMode,
    caps?: CapsStyle,
    joints?: JointStyle,
    miterLimit?: number,
  ): void {
    appendMorphShapeLineStyle(this.raw, start, end, pixelHinting, scaleMode, caps, joints, miterLimit);
  }

  appendMorphShapePath(morph?: Readonly<PathMorph>): Path {
    return Path.from(appendMorphShapePath(this.raw, morph));
  }

  restorePaintBindings(snapshot: MorphShapeBindingSnapshot<MorphShapePaintBinding>): boolean {
    return restoreMorphShapePaintBindings(this.raw, snapshot);
  }

  restorePathBindings(snapshot: MorphShapeBindingSnapshot<MorphShapePathBinding>): boolean {
    return restoreMorphShapePathBindings(this.raw, snapshot);
  }

  savePaintBindings(): MorphShapeBindingSnapshot<MorphShapePaintBinding> | null {
    return saveMorphShapePaintBindings(this.raw);
  }

  savePathBindings(): MorphShapeBindingSnapshot<MorphShapePathBinding> | null {
    return saveMorphShapePathBindings(this.raw);
  }

  setPrimaryMorph(morph: Readonly<PathMorph>): boolean {
    return setMorphShapePrimaryMorph(this.raw, morph);
  }
}
