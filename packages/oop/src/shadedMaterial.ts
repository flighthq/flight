import type {
  Modifier as ModifierRaw,
  ShadedMaterial as ShadedMaterialRaw,
  ShadedMaterialOptions,
} from '@flighthq/shading/contract';
import { ShadedMaterialKind, createShadedMaterial } from '@flighthq/shading/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class ShadedMaterial extends Material3D {
  static {
    registerEntityClass(ShadedMaterialKind, ShadedMaterial);
  }

  declare readonly raw: ShadedMaterialRaw;

  constructor(raw: ShadedMaterialRaw = createShadedMaterial()) {
    super(raw);
  }

  static createShadedMaterial(options?: Readonly<ShadedMaterialOptions>): ShadedMaterial {
    return new ShadedMaterial(createShadedMaterial(options));
  }

  static override from(raw: ShadedMaterialRaw): ShadedMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ShadedMaterial
        ? (new Class(raw) as ShadedMaterial)
        : new ShadedMaterial(raw);
    }
    if (wrapper instanceof ShadedMaterial) return wrapper;
    throw new TypeError('Cannot create ShadedMaterial: the entity already has a different wrapper');
  }

  get diffuse(): number {
    return this.raw.diffuse;
  }

  set diffuse(value: number) {
    this.raw.diffuse = value;
  }

  get diffuseMap(): Texture | null {
    return this.raw.diffuseMap;
  }

  set diffuseMap(value: Texture | null) {
    this.raw.diffuseMap = value;
  }

  override get kind(): ShadedMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get modifiers(): readonly ModifierRaw[] {
    return this.raw.modifiers;
  }

  set modifiers(value: readonly ModifierRaw[]) {
    this.raw.modifiers = value;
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

  get shininess(): number {
    return this.raw.shininess;
  }

  set shininess(value: number) {
    this.raw.shininess = value;
  }

  get specular(): number {
    return this.raw.specular;
  }

  set specular(value: number) {
    this.raw.specular = value;
  }

  get specularMap(): Texture | null {
    return this.raw.specularMap;
  }

  set specularMap(value: Texture | null) {
    this.raw.specularMap = value;
  }
}
