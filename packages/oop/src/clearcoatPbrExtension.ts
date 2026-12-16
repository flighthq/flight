import type { ClearcoatPbrExtension as ClearcoatPbrExtensionRaw, PbrUvSet } from '@flighthq/materials/contract';
import {
  ClearcoatPbrExtensionKind,
  createClearcoatPbrExtension,
  isValidClearcoatPbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class ClearcoatPbrExtension extends PbrExtension {
  static {
    registerEntityClass(ClearcoatPbrExtensionKind, ClearcoatPbrExtension);
  }

  declare readonly raw: ClearcoatPbrExtensionRaw;

  constructor(raw: ClearcoatPbrExtensionRaw = createClearcoatPbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<ClearcoatPbrExtensionRaw>>): ClearcoatPbrExtension {
    return new ClearcoatPbrExtension(createClearcoatPbrExtension(opts));
  }

  static override from(raw: ClearcoatPbrExtensionRaw): ClearcoatPbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ClearcoatPbrExtension
        ? (new Class(raw) as ClearcoatPbrExtension)
        : new ClearcoatPbrExtension(raw);
    }
    if (wrapper instanceof ClearcoatPbrExtension) return wrapper;
    throw new TypeError('Cannot create ClearcoatPbrExtension: the entity already has a different wrapper');
  }

  get clearcoat(): number {
    return this.raw.clearcoat;
  }

  set clearcoat(value: number) {
    this.raw.clearcoat = value;
  }

  get clearcoatMap(): Texture | null {
    return this.raw.clearcoatMap;
  }

  set clearcoatMap(value: Texture | null) {
    this.raw.clearcoatMap = value;
  }

  get clearcoatMapUvSet(): PbrUvSet {
    return this.raw.clearcoatMapUvSet;
  }

  set clearcoatMapUvSet(value: PbrUvSet) {
    this.raw.clearcoatMapUvSet = value;
  }

  get clearcoatNormalMap(): Texture | null {
    return this.raw.clearcoatNormalMap;
  }

  set clearcoatNormalMap(value: Texture | null) {
    this.raw.clearcoatNormalMap = value;
  }

  get clearcoatNormalMapUvSet(): PbrUvSet {
    return this.raw.clearcoatNormalMapUvSet;
  }

  set clearcoatNormalMapUvSet(value: PbrUvSet) {
    this.raw.clearcoatNormalMapUvSet = value;
  }

  get clearcoatNormalScale(): number {
    return this.raw.clearcoatNormalScale;
  }

  set clearcoatNormalScale(value: number) {
    this.raw.clearcoatNormalScale = value;
  }

  get clearcoatRoughness(): number {
    return this.raw.clearcoatRoughness;
  }

  set clearcoatRoughness(value: number) {
    this.raw.clearcoatRoughness = value;
  }

  get clearcoatRoughnessMap(): Texture | null {
    return this.raw.clearcoatRoughnessMap;
  }

  set clearcoatRoughnessMap(value: Texture | null) {
    this.raw.clearcoatRoughnessMap = value;
  }

  get clearcoatRoughnessMapUvSet(): PbrUvSet {
    return this.raw.clearcoatRoughnessMapUvSet;
  }

  set clearcoatRoughnessMapUvSet(value: PbrUvSet) {
    this.raw.clearcoatRoughnessMapUvSet = value;
  }

  override get kind(): 'ClearcoatPbrExtension' {
    return this.raw.kind;
  }

  isValid(): boolean {
    return isValidClearcoatPbrExtension(this.raw);
  }
}
