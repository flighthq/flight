import type { BlinnPhongMaterial as BlinnPhongMaterialRaw } from '@flighthq/materials/contract';
import { BlinnPhongMaterialKind, createBlinnPhongMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class BlinnPhongMaterial extends Material3D {
  static {
    registerEntityClass(BlinnPhongMaterialKind, BlinnPhongMaterial);
  }

  declare readonly raw: BlinnPhongMaterialRaw;

  constructor(raw: BlinnPhongMaterialRaw = createBlinnPhongMaterial()) {
    super(raw);
  }

  static createBlinnPhongMaterial(opts?: Readonly<Partial<BlinnPhongMaterialRaw>>): BlinnPhongMaterial {
    return new BlinnPhongMaterial(createBlinnPhongMaterial(opts));
  }

  static override from(raw: BlinnPhongMaterialRaw): BlinnPhongMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BlinnPhongMaterial
        ? (new Class(raw) as BlinnPhongMaterial)
        : new BlinnPhongMaterial(raw);
    }
    if (wrapper instanceof BlinnPhongMaterial) return wrapper;
    throw new TypeError('Cannot create BlinnPhongMaterial: the entity already has a different wrapper');
  }

  get alphaMap(): Texture | null {
    return this.raw.alphaMap;
  }

  set alphaMap(value: Texture | null) {
    this.raw.alphaMap = value;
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

  override get kind(): BlinnPhongMaterialRaw['kind'] {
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
}
