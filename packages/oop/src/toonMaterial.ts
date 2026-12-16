import type { ToonMaterial as ToonMaterialRaw } from '@flighthq/materials/contract';
import { ToonMaterialKind, createToonMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class ToonMaterial extends Material3D {
  static {
    registerEntityClass(ToonMaterialKind, ToonMaterial);
  }

  declare readonly raw: ToonMaterialRaw;

  constructor(raw: ToonMaterialRaw = createToonMaterial()) {
    super(raw);
  }

  static createToonMaterial(opts?: Readonly<Partial<ToonMaterialRaw>>): ToonMaterial {
    return new ToonMaterial(createToonMaterial(opts));
  }

  static override from(raw: ToonMaterialRaw): ToonMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ToonMaterial
        ? (new Class(raw) as ToonMaterial)
        : new ToonMaterial(raw);
    }
    if (wrapper instanceof ToonMaterial) return wrapper;
    throw new TypeError('Cannot create ToonMaterial: the entity already has a different wrapper');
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

  override get kind(): ToonMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get ramp(): Texture | null {
    return this.raw.ramp;
  }

  set ramp(value: Texture | null) {
    this.raw.ramp = value;
  }

  get steps(): number {
    return this.raw.steps;
  }

  set steps(value: number) {
    this.raw.steps = value;
  }
}
