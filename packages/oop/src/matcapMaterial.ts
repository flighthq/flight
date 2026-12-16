import type { MatcapMaterial as MatcapMaterialRaw } from '@flighthq/materials/contract';
import { MatcapMaterialKind, createMatcapMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class MatcapMaterial extends Material3D {
  static {
    registerEntityClass(MatcapMaterialKind, MatcapMaterial);
  }

  declare readonly raw: MatcapMaterialRaw;

  constructor(raw: MatcapMaterialRaw = createMatcapMaterial()) {
    super(raw);
  }

  static createMatcapMaterial(opts?: Readonly<Partial<MatcapMaterialRaw>>): MatcapMaterial {
    return new MatcapMaterial(createMatcapMaterial(opts));
  }

  static override from(raw: MatcapMaterialRaw): MatcapMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof MatcapMaterial
        ? (new Class(raw) as MatcapMaterial)
        : new MatcapMaterial(raw);
    }
    if (wrapper instanceof MatcapMaterial) return wrapper;
    throw new TypeError('Cannot create MatcapMaterial: the entity already has a different wrapper');
  }

  override get kind(): MatcapMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get matcap(): Texture | null {
    return this.raw.matcap;
  }

  set matcap(value: Texture | null) {
    this.raw.matcap = value;
  }

  get tint(): number {
    return this.raw.tint;
  }

  set tint(value: number) {
    this.raw.tint = value;
  }
}
