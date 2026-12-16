import type { Kind } from '@flighthq/entity/contract';
import type { Material as MaterialRaw } from '@flighthq/materials/contract';
import { cloneMaterial, copyMaterial, createMaterial, equalsMaterial } from '@flighthq/materials/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Material extends Entity {
  declare readonly raw: MaterialRaw;

  constructor(raw: MaterialRaw) {
    super(raw);
  }

  static create(kind: Kind): Material {
    return new Material(createMaterial(kind));
  }

  static override from(raw: MaterialRaw): Material {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Material ? (new Class(raw) as Material) : new Material(raw);
    }
    if (wrapper instanceof Material) return wrapper;
    throw new TypeError('Cannot create Material: the entity already has a different wrapper');
  }

  get kind(): Kind {
    return this.raw.kind;
  }

  get name(): string | null | undefined {
    return this.raw.name;
  }

  set name(value: string | null | undefined) {
    this.raw.name = value;
  }

  clone(): Material {
    return Material.from(cloneMaterial(this.raw));
  }

  copy(out: Material = this): Material {
    copyMaterial(out.raw, this.raw);
    return out;
  }

  equals(b: Material | Readonly<MaterialRaw>): boolean {
    return equalsMaterial(this.raw, b instanceof Entity ? b.raw : b);
  }
}
