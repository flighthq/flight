import type { EmissiveMaterial as EmissiveMaterialRaw } from '@flighthq/materials/contract';
import { EmissiveMaterialKind, createEmissiveMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class EmissiveMaterial extends Material3D {
  static {
    registerEntityClass(EmissiveMaterialKind, EmissiveMaterial);
  }

  declare readonly raw: EmissiveMaterialRaw;

  constructor(raw: EmissiveMaterialRaw = createEmissiveMaterial()) {
    super(raw);
  }

  static createEmissiveMaterial(opts?: Readonly<Partial<EmissiveMaterialRaw>>): EmissiveMaterial {
    return new EmissiveMaterial(createEmissiveMaterial(opts));
  }

  static override from(raw: EmissiveMaterialRaw): EmissiveMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof EmissiveMaterial
        ? (new Class(raw) as EmissiveMaterial)
        : new EmissiveMaterial(raw);
    }
    if (wrapper instanceof EmissiveMaterial) return wrapper;
    throw new TypeError('Cannot create EmissiveMaterial: the entity already has a different wrapper');
  }

  get emissive(): number {
    return this.raw.emissive;
  }

  set emissive(value: number) {
    this.raw.emissive = value;
  }

  get emissiveMap(): Texture | null {
    return this.raw.emissiveMap;
  }

  set emissiveMap(value: Texture | null) {
    this.raw.emissiveMap = value;
  }

  get emissiveStrength(): number {
    return this.raw.emissiveStrength;
  }

  set emissiveStrength(value: number) {
    this.raw.emissiveStrength = value;
  }

  override get kind(): EmissiveMaterialRaw['kind'] {
    return this.raw.kind;
  }
}
