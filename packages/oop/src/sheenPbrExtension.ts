import type { PbrUvSet, SheenPbrExtension as SheenPbrExtensionRaw } from '@flighthq/materials/contract';
import { SheenPbrExtensionKind, createSheenPbrExtension, isValidSheenPbrExtension } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class SheenPbrExtension extends PbrExtension {
  static {
    registerEntityClass(SheenPbrExtensionKind, SheenPbrExtension);
  }

  declare readonly raw: SheenPbrExtensionRaw;

  constructor(raw: SheenPbrExtensionRaw = createSheenPbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<SheenPbrExtensionRaw>>): SheenPbrExtension {
    return new SheenPbrExtension(createSheenPbrExtension(opts));
  }

  static override from(raw: SheenPbrExtensionRaw): SheenPbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SheenPbrExtension
        ? (new Class(raw) as SheenPbrExtension)
        : new SheenPbrExtension(raw);
    }
    if (wrapper instanceof SheenPbrExtension) return wrapper;
    throw new TypeError('Cannot create SheenPbrExtension: the entity already has a different wrapper');
  }

  override get kind(): 'SheenPbrExtension' {
    return this.raw.kind;
  }

  get sheenColor(): number {
    return this.raw.sheenColor;
  }

  set sheenColor(value: number) {
    this.raw.sheenColor = value;
  }

  get sheenColorMap(): Texture | null {
    return this.raw.sheenColorMap;
  }

  set sheenColorMap(value: Texture | null) {
    this.raw.sheenColorMap = value;
  }

  get sheenColorMapUvSet(): PbrUvSet {
    return this.raw.sheenColorMapUvSet;
  }

  set sheenColorMapUvSet(value: PbrUvSet) {
    this.raw.sheenColorMapUvSet = value;
  }

  get sheenRoughness(): number {
    return this.raw.sheenRoughness;
  }

  set sheenRoughness(value: number) {
    this.raw.sheenRoughness = value;
  }

  get sheenRoughnessMap(): Texture | null {
    return this.raw.sheenRoughnessMap;
  }

  set sheenRoughnessMap(value: Texture | null) {
    this.raw.sheenRoughnessMap = value;
  }

  get sheenRoughnessMapUvSet(): PbrUvSet {
    return this.raw.sheenRoughnessMapUvSet;
  }

  set sheenRoughnessMapUvSet(value: PbrUvSet) {
    this.raw.sheenRoughnessMapUvSet = value;
  }

  isValid(): boolean {
    return isValidSheenPbrExtension(this.raw);
  }
}
