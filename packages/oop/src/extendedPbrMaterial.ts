import type {
  ExtendedPbrMaterial as ExtendedPbrMaterialRaw,
  GlassExtendedPbrMaterialOptions,
  PbrExtension as PbrExtensionRaw,
  StandardPbrMaterialProperties as StandardPbrMaterialPropertiesRaw,
} from '@flighthq/materials/contract';
import {
  ExtendedPbrMaterialKind,
  createExtendedPbrMaterial,
  createGlassExtendedPbrMaterial,
} from '@flighthq/materials/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';
import { StandardPbrMaterialProperties } from './standardPbrMaterialProperties.ts';

export class ExtendedPbrMaterial extends Material3D {
  static {
    registerEntityClass(ExtendedPbrMaterialKind, ExtendedPbrMaterial);
  }

  declare readonly raw: ExtendedPbrMaterialRaw;

  constructor(raw: ExtendedPbrMaterialRaw = createExtendedPbrMaterial()) {
    super(raw);
  }

  static createExtendedPbrMaterial(opts?: Readonly<Partial<ExtendedPbrMaterialRaw>>): ExtendedPbrMaterial {
    return new ExtendedPbrMaterial(createExtendedPbrMaterial(opts));
  }

  static createGlass(opts?: Readonly<GlassExtendedPbrMaterialOptions>): ExtendedPbrMaterial {
    return ExtendedPbrMaterial.from(createGlassExtendedPbrMaterial(opts));
  }

  static override from(raw: ExtendedPbrMaterialRaw): ExtendedPbrMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ExtendedPbrMaterial
        ? (new Class(raw) as ExtendedPbrMaterial)
        : new ExtendedPbrMaterial(raw);
    }
    if (wrapper instanceof ExtendedPbrMaterial) return wrapper;
    throw new TypeError('Cannot create ExtendedPbrMaterial: the entity already has a different wrapper');
  }

  get extensions(): readonly PbrExtensionRaw[] {
    return this.raw.extensions;
  }

  set extensions(value: readonly PbrExtensionRaw[]) {
    this.raw.extensions = value;
  }

  override get kind(): 'ExtendedPbrMaterial' {
    return this.raw.kind;
  }

  get standard(): StandardPbrMaterialProperties {
    const raw = this.raw.standard;
    return StandardPbrMaterialProperties.from(raw);
  }

  set standard(value: StandardPbrMaterialProperties | StandardPbrMaterialPropertiesRaw) {
    this.raw.standard = value instanceof Entity ? value.raw : value;
  }
}
