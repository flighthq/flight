import type { LambertMaterial as LambertMaterialRaw } from '@flighthq/materials/contract';
import { LambertMaterialKind, createLambertMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class LambertMaterial extends Material3D {
  static {
    registerEntityClass(LambertMaterialKind, LambertMaterial);
  }

  declare readonly raw: LambertMaterialRaw;

  constructor(raw: LambertMaterialRaw = createLambertMaterial()) {
    super(raw);
  }

  static createLambertMaterial(opts?: Readonly<Partial<LambertMaterialRaw>>): LambertMaterial {
    return new LambertMaterial(createLambertMaterial(opts));
  }

  static override from(raw: LambertMaterialRaw): LambertMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LambertMaterial
        ? (new Class(raw) as LambertMaterial)
        : new LambertMaterial(raw);
    }
    if (wrapper instanceof LambertMaterial) return wrapper;
    throw new TypeError('Cannot create LambertMaterial: the entity already has a different wrapper');
  }

  get diffuse(): number {
    return this.raw.diffuse;
  }

  set diffuse(value: number) {
    this.raw.diffuse = value;
  }

  get diffuseMap(): Texture | null {
    return this.raw.diffuseMap;
  }

  set diffuseMap(value: Texture | null) {
    this.raw.diffuseMap = value;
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

  override get kind(): LambertMaterialRaw['kind'] {
    return this.raw.kind;
  }
}
