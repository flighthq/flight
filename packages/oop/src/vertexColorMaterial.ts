import type { VertexColorMaterial as VertexColorMaterialRaw } from '@flighthq/materials/contract';
import { VertexColorMaterialKind, createVertexColorMaterial } from '@flighthq/materials/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class VertexColorMaterial extends Material3D {
  static {
    registerEntityClass(VertexColorMaterialKind, VertexColorMaterial);
  }

  declare readonly raw: VertexColorMaterialRaw;

  constructor(raw: VertexColorMaterialRaw = createVertexColorMaterial()) {
    super(raw);
  }

  static createVertexColorMaterial(opts?: Readonly<Partial<VertexColorMaterialRaw>>): VertexColorMaterial {
    return new VertexColorMaterial(createVertexColorMaterial(opts));
  }

  static override from(raw: VertexColorMaterialRaw): VertexColorMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof VertexColorMaterial
        ? (new Class(raw) as VertexColorMaterial)
        : new VertexColorMaterial(raw);
    }
    if (wrapper instanceof VertexColorMaterial) return wrapper;
    throw new TypeError('Cannot create VertexColorMaterial: the entity already has a different wrapper');
  }

  override get kind(): VertexColorMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get tint(): number {
    return this.raw.tint;
  }

  set tint(value: number) {
    this.raw.tint = value;
  }
}
