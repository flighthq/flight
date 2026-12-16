import type { MaterialConversionExplanation, PhongMaterial as PhongMaterialRaw } from '@flighthq/materials/contract';
import { PhongMaterialKind, createPhongMaterial, explainPhongConversion } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class PhongMaterial extends Material3D {
  static {
    registerEntityClass(PhongMaterialKind, PhongMaterial);
  }

  declare readonly raw: PhongMaterialRaw;

  constructor(raw: PhongMaterialRaw = createPhongMaterial()) {
    super(raw);
  }

  static createPhongMaterial(opts?: Readonly<Partial<PhongMaterialRaw>>): PhongMaterial {
    return new PhongMaterial(createPhongMaterial(opts));
  }

  static override from(raw: PhongMaterialRaw): PhongMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PhongMaterial
        ? (new Class(raw) as PhongMaterial)
        : new PhongMaterial(raw);
    }
    if (wrapper instanceof PhongMaterial) return wrapper;
    throw new TypeError('Cannot create PhongMaterial: the entity already has a different wrapper');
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

  override get kind(): PhongMaterialRaw['kind'] {
    return this.raw.kind;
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

  explainConversion(): MaterialConversionExplanation {
    return explainPhongConversion(this.raw);
  }
}
