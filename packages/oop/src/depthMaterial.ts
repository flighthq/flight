import type { DepthMaterial as DepthMaterialRaw } from '@flighthq/materials/contract';
import { DepthMaterialKind, createDepthMaterial } from '@flighthq/materials/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class DepthMaterial extends Material3D {
  static {
    registerEntityClass(DepthMaterialKind, DepthMaterial);
  }

  declare readonly raw: DepthMaterialRaw;

  constructor(raw: DepthMaterialRaw = createDepthMaterial()) {
    super(raw);
  }

  static createDepthMaterial(opts?: Readonly<Partial<DepthMaterialRaw>>): DepthMaterial {
    return new DepthMaterial(createDepthMaterial(opts));
  }

  static override from(raw: DepthMaterialRaw): DepthMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DepthMaterial
        ? (new Class(raw) as DepthMaterial)
        : new DepthMaterial(raw);
    }
    if (wrapper instanceof DepthMaterial) return wrapper;
    throw new TypeError('Cannot create DepthMaterial: the entity already has a different wrapper');
  }

  get far(): number {
    return this.raw.far;
  }

  set far(value: number) {
    this.raw.far = value;
  }

  override get kind(): DepthMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get near(): number {
    return this.raw.near;
  }

  set near(value: number) {
    this.raw.near = value;
  }
}
