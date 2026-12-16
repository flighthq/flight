import type { StandardMaterial as StandardMaterialRaw } from '@flighthq/materials/contract';
import { StandardMaterialKind, createStandardMaterial } from '@flighthq/materials/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material } from './material.ts';

export class StandardMaterial extends Material {
  static {
    registerEntityClass(StandardMaterialKind, StandardMaterial);
  }

  declare readonly raw: StandardMaterialRaw;

  constructor(raw: StandardMaterialRaw = createStandardMaterial()) {
    super(raw);
  }

  static createStandardMaterial(options?: Readonly<Partial<StandardMaterialRaw>>): StandardMaterial {
    return new StandardMaterial(createStandardMaterial(options));
  }

  static override from(raw: StandardMaterialRaw): StandardMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof StandardMaterial
        ? (new Class(raw) as StandardMaterial)
        : new StandardMaterial(raw);
    }
    if (wrapper instanceof StandardMaterial) return wrapper;
    throw new TypeError('Cannot create StandardMaterial: the entity already has a different wrapper');
  }

  override get kind(): StandardMaterialKind {
    return this.raw.kind;
  }
}
