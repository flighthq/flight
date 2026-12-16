import type {
  MaterialConversionExplanation,
  SpecularGlossinessPbrMaterial as SpecularGlossinessPbrMaterialRaw,
} from '@flighthq/materials/contract';
import {
  SpecularGlossinessPbrMaterialKind,
  createSpecularGlossinessPbrMaterial,
  explainSpecularGlossinessConversion,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';

export class SpecularGlossinessPbrMaterial extends Material3D {
  static {
    registerEntityClass(SpecularGlossinessPbrMaterialKind, SpecularGlossinessPbrMaterial);
  }

  declare readonly raw: SpecularGlossinessPbrMaterialRaw;

  constructor(raw: SpecularGlossinessPbrMaterialRaw = createSpecularGlossinessPbrMaterial()) {
    super(raw);
  }

  static createSpecularGlossinessPbrMaterial(
    opts?: Readonly<Partial<SpecularGlossinessPbrMaterialRaw>>,
  ): SpecularGlossinessPbrMaterial {
    return new SpecularGlossinessPbrMaterial(createSpecularGlossinessPbrMaterial(opts));
  }

  static override from(raw: SpecularGlossinessPbrMaterialRaw): SpecularGlossinessPbrMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SpecularGlossinessPbrMaterial
        ? (new Class(raw) as SpecularGlossinessPbrMaterial)
        : new SpecularGlossinessPbrMaterial(raw);
    }
    if (wrapper instanceof SpecularGlossinessPbrMaterial) return wrapper;
    throw new TypeError('Cannot create SpecularGlossinessPbrMaterial: the entity already has a different wrapper');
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

  get emissive(): number {
    return this.raw.emissive;
  }

  set emissive(value: number) {
    this.raw.emissive = value;
  }

  get emissiveMap(): Texture | null {
    return this.raw.emissiveMap;
  }

  set emissiveMap(value: Texture | null) {
    this.raw.emissiveMap = value;
  }

  get emissiveStrength(): number {
    return this.raw.emissiveStrength;
  }

  set emissiveStrength(value: number) {
    this.raw.emissiveStrength = value;
  }

  get glossiness(): number {
    return this.raw.glossiness;
  }

  set glossiness(value: number) {
    this.raw.glossiness = value;
  }

  override get kind(): SpecularGlossinessPbrMaterialRaw['kind'] {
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

  get occlusionMap(): Texture | null {
    return this.raw.occlusionMap;
  }

  set occlusionMap(value: Texture | null) {
    this.raw.occlusionMap = value;
  }

  get occlusionStrength(): number {
    return this.raw.occlusionStrength;
  }

  set occlusionStrength(value: number) {
    this.raw.occlusionStrength = value;
  }

  get specular(): number {
    return this.raw.specular;
  }

  set specular(value: number) {
    this.raw.specular = value;
  }

  get specularGlossinessMap(): Texture | null {
    return this.raw.specularGlossinessMap;
  }

  set specularGlossinessMap(value: Texture | null) {
    this.raw.specularGlossinessMap = value;
  }

  explainConversion(): MaterialConversionExplanation {
    return explainSpecularGlossinessConversion(this.raw);
  }
}
