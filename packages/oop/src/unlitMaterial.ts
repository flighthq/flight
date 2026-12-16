import type { UnlitMaterial as UnlitMaterialRaw } from '@flighthq/materials/contract';
import { UnlitMaterialKind, createUnlitMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class UnlitMaterial extends Material3D {
  static {
    registerEntityClass(UnlitMaterialKind, UnlitMaterial);
  }

  declare readonly raw: UnlitMaterialRaw;

  constructor(raw: UnlitMaterialRaw = createUnlitMaterial()) {
    super(raw);
  }

  static createUnlitMaterial(opts?: Readonly<Partial<UnlitMaterialRaw>>): UnlitMaterial {
    return new UnlitMaterial(createUnlitMaterial(opts));
  }

  static override from(raw: UnlitMaterialRaw): UnlitMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof UnlitMaterial
        ? (new Class(raw) as UnlitMaterial)
        : new UnlitMaterial(raw);
    }
    if (wrapper instanceof UnlitMaterial) return wrapper;
    throw new TypeError('Cannot create UnlitMaterial: the entity already has a different wrapper');
  }

  get baseColor(): number {
    return this.raw.baseColor;
  }

  set baseColor(value: number) {
    this.raw.baseColor = value;
  }

  get baseColorMap(): Texture | null {
    return this.raw.baseColorMap;
  }

  set baseColorMap(value: Texture | null) {
    this.raw.baseColorMap = value;
  }

  override get kind(): UnlitMaterialRaw['kind'] {
    return this.raw.kind;
  }
}
