import type {
  PbrUvSet,
  WrappedDiffusePbrExtension as WrappedDiffusePbrExtensionRaw,
} from '@flighthq/materials/contract';
import {
  WrappedDiffusePbrExtensionKind,
  createWrappedDiffusePbrExtension,
  isValidWrappedDiffusePbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class WrappedDiffusePbrExtension extends PbrExtension {
  static {
    registerEntityClass(WrappedDiffusePbrExtensionKind, WrappedDiffusePbrExtension);
  }

  declare readonly raw: WrappedDiffusePbrExtensionRaw;

  constructor(raw: WrappedDiffusePbrExtensionRaw = createWrappedDiffusePbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<WrappedDiffusePbrExtensionRaw>>): WrappedDiffusePbrExtension {
    return new WrappedDiffusePbrExtension(createWrappedDiffusePbrExtension(opts));
  }

  static override from(raw: WrappedDiffusePbrExtensionRaw): WrappedDiffusePbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof WrappedDiffusePbrExtension
        ? (new Class(raw) as WrappedDiffusePbrExtension)
        : new WrappedDiffusePbrExtension(raw);
    }
    if (wrapper instanceof WrappedDiffusePbrExtension) return wrapper;
    throw new TypeError('Cannot create WrappedDiffusePbrExtension: the entity already has a different wrapper');
  }

  override get kind(): 'WrappedDiffusePbrExtension' {
    return this.raw.kind;
  }

  get thickness(): number {
    return this.raw.thickness;
  }

  set thickness(value: number) {
    this.raw.thickness = value;
  }

  get thicknessMap(): Texture | null {
    return this.raw.thicknessMap;
  }

  set thicknessMap(value: Texture | null) {
    this.raw.thicknessMap = value;
  }

  get thicknessMapUvSet(): PbrUvSet {
    return this.raw.thicknessMapUvSet;
  }

  set thicknessMapUvSet(value: PbrUvSet) {
    this.raw.thicknessMapUvSet = value;
  }

  get wrappedDiffuseColor(): number {
    return this.raw.wrappedDiffuseColor;
  }

  set wrappedDiffuseColor(value: number) {
    this.raw.wrappedDiffuseColor = value;
  }

  get wrappedDiffuseMap(): Texture | null {
    return this.raw.wrappedDiffuseMap;
  }

  set wrappedDiffuseMap(value: Texture | null) {
    this.raw.wrappedDiffuseMap = value;
  }

  get wrappedDiffuseMapUvSet(): PbrUvSet {
    return this.raw.wrappedDiffuseMapUvSet;
  }

  set wrappedDiffuseMapUvSet(value: PbrUvSet) {
    this.raw.wrappedDiffuseMapUvSet = value;
  }

  get wrappedDiffuseStrength(): number {
    return this.raw.wrappedDiffuseStrength;
  }

  set wrappedDiffuseStrength(value: number) {
    this.raw.wrappedDiffuseStrength = value;
  }

  isValid(): boolean {
    return isValidWrappedDiffusePbrExtension(this.raw);
  }
}
