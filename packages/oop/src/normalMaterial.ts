import type { NormalMaterial as NormalMaterialRaw } from '@flighthq/materials/contract';
import { NormalMaterialKind, createNormalMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class NormalMaterial extends Material3D {
  static {
    registerEntityClass(NormalMaterialKind, NormalMaterial);
  }

  declare readonly raw: NormalMaterialRaw;

  constructor(raw: NormalMaterialRaw = createNormalMaterial()) {
    super(raw);
  }

  static createNormalMaterial(opts?: Readonly<Partial<NormalMaterialRaw>>): NormalMaterial {
    return new NormalMaterial(createNormalMaterial(opts));
  }

  static override from(raw: NormalMaterialRaw): NormalMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof NormalMaterial
        ? (new Class(raw) as NormalMaterial)
        : new NormalMaterial(raw);
    }
    if (wrapper instanceof NormalMaterial) return wrapper;
    throw new TypeError('Cannot create NormalMaterial: the entity already has a different wrapper');
  }

  override get kind(): NormalMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get normalMap(): Texture | null {
    return this.raw.normalMap;
  }

  set normalMap(value: Texture | null) {
    this.raw.normalMap = value;
  }

  get normalScale(): number {
    return this.raw.normalScale;
  }

  set normalScale(value: number) {
    this.raw.normalScale = value;
  }
}
