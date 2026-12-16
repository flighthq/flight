import type { AnisotropyPbrExtension as AnisotropyPbrExtensionRaw, PbrUvSet } from '@flighthq/materials/contract';
import {
  AnisotropyPbrExtensionKind,
  createAnisotropyPbrExtension,
  isValidAnisotropyPbrExtension,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { PbrExtension } from './pbrExtension.ts';

export class AnisotropyPbrExtension extends PbrExtension {
  static {
    registerEntityClass(AnisotropyPbrExtensionKind, AnisotropyPbrExtension);
  }

  declare readonly raw: AnisotropyPbrExtensionRaw;

  constructor(raw: AnisotropyPbrExtensionRaw = createAnisotropyPbrExtension()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<AnisotropyPbrExtensionRaw>>): AnisotropyPbrExtension {
    return new AnisotropyPbrExtension(createAnisotropyPbrExtension(opts));
  }

  static override from(raw: AnisotropyPbrExtensionRaw): AnisotropyPbrExtension {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AnisotropyPbrExtension
        ? (new Class(raw) as AnisotropyPbrExtension)
        : new AnisotropyPbrExtension(raw);
    }
    if (wrapper instanceof AnisotropyPbrExtension) return wrapper;
    throw new TypeError('Cannot create AnisotropyPbrExtension: the entity already has a different wrapper');
  }

  get anisotropyMap(): Texture | null {
    return this.raw.anisotropyMap;
  }

  set anisotropyMap(value: Texture | null) {
    this.raw.anisotropyMap = value;
  }

  get anisotropyMapUvSet(): PbrUvSet {
    return this.raw.anisotropyMapUvSet;
  }

  set anisotropyMapUvSet(value: PbrUvSet) {
    this.raw.anisotropyMapUvSet = value;
  }

  get anisotropyRotation(): number {
    return this.raw.anisotropyRotation;
  }

  set anisotropyRotation(value: number) {
    this.raw.anisotropyRotation = value;
  }

  get anisotropyStrength(): number {
    return this.raw.anisotropyStrength;
  }

  set anisotropyStrength(value: number) {
    this.raw.anisotropyStrength = value;
  }

  override get kind(): 'AnisotropyPbrExtension' {
    return this.raw.kind;
  }

  isValid(): boolean {
    return isValidAnisotropyPbrExtension(this.raw);
  }
}
