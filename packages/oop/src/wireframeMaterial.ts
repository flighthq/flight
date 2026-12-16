import type { WireframeMaterial as WireframeMaterialRaw } from '@flighthq/materials/contract';
import { WireframeMaterialKind, createWireframeMaterial } from '@flighthq/materials/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class WireframeMaterial extends Material3D {
  static {
    registerEntityClass(WireframeMaterialKind, WireframeMaterial);
  }

  declare readonly raw: WireframeMaterialRaw;

  constructor(raw: WireframeMaterialRaw = createWireframeMaterial()) {
    super(raw);
  }

  static createWireframeMaterial(opts?: Readonly<Partial<WireframeMaterialRaw>>): WireframeMaterial {
    return new WireframeMaterial(createWireframeMaterial(opts));
  }

  static override from(raw: WireframeMaterialRaw): WireframeMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof WireframeMaterial
        ? (new Class(raw) as WireframeMaterial)
        : new WireframeMaterial(raw);
    }
    if (wrapper instanceof WireframeMaterial) return wrapper;
    throw new TypeError('Cannot create WireframeMaterial: the entity already has a different wrapper');
  }

  get color(): number {
    return this.raw.color;
  }

  set color(value: number) {
    this.raw.color = value;
  }

  override get kind(): WireframeMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get thickness(): number {
    return this.raw.thickness;
  }

  set thickness(value: number) {
    this.raw.thickness = value;
  }
}
