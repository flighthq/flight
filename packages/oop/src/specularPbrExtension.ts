import type { PbrUvSet, SpecularPbrExtension as SpecularPbrExtensionRaw } from '@flighthq/materials/contract';
import {
  SpecularPbrExtensionKind,
  createSpecularPbrExtension,
  isValidSpecularPbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class SpecularPbrExtension extends PbrExtension {
  static {
    registerEntityClass(SpecularPbrExtensionKind, SpecularPbrExtension);
  }

  declare readonly raw: SpecularPbrExtensionRaw;

  constructor(raw: SpecularPbrExtensionRaw = createSpecularPbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<SpecularPbrExtensionRaw>>): SpecularPbrExtension {
    return new SpecularPbrExtension(createSpecularPbrExtension(opts));
  }

  static override from(raw: SpecularPbrExtensionRaw): SpecularPbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SpecularPbrExtension
        ? (new Class(raw) as SpecularPbrExtension)
        : new SpecularPbrExtension(raw);
    }
    if (wrapper instanceof SpecularPbrExtension) return wrapper;
    throw new TypeError('Cannot create SpecularPbrExtension: the entity already has a different wrapper');
  }

  override get kind(): 'SpecularPbrExtension' {
    return this.raw.kind;
  }

  get specular(): number {
    return this.raw.specular;
  }

  set specular(value: number) {
    this.raw.specular = value;
  }

  get specularColor(): number {
    return this.raw.specularColor;
  }

  set specularColor(value: number) {
    this.raw.specularColor = value;
  }

  get specularColorMap(): Texture | null {
    return this.raw.specularColorMap;
  }

  set specularColorMap(value: Texture | null) {
    this.raw.specularColorMap = value;
  }

  get specularColorMapUvSet(): PbrUvSet {
    return this.raw.specularColorMapUvSet;
  }

  set specularColorMapUvSet(value: PbrUvSet) {
    this.raw.specularColorMapUvSet = value;
  }

  get specularMap(): Texture | null {
    return this.raw.specularMap;
  }

  set specularMap(value: Texture | null) {
    this.raw.specularMap = value;
  }

  get specularMapUvSet(): PbrUvSet {
    return this.raw.specularMapUvSet;
  }

  set specularMapUvSet(value: PbrUvSet) {
    this.raw.specularMapUvSet = value;
  }

  isValid(): boolean {
    return isValidSpecularPbrExtension(this.raw);
  }
}
