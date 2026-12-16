import type {
  PhongMaterial as PhongMaterialRaw,
  StandardPbrMaterial as StandardPbrMaterialRaw,
  StandardPbrMaterialProperties as StandardPbrMaterialPropertiesRaw,
} from '@flighthq/materials/contract';
import {
  StandardPbrMaterialKind,
  convertPhongToStandardPbrMaterial,
  createAluminumStandardPbrMaterial,
  createCarbonStandardPbrMaterial,
  createGoldStandardPbrMaterial,
  createIronStandardPbrMaterial,
  createMarbleStandardPbrMaterial,
  createPlasticStandardPbrMaterial,
  createRubberStandardPbrMaterial,
  createSilverStandardPbrMaterial,
  createSkinStandardPbrMaterial,
  createStandardPbrMaterial,
  createWoodStandardPbrMaterial,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material3D } from './material3D.ts';
import type { PhongMaterial } from './phongMaterial.ts';

export class StandardPbrMaterial extends Material3D {
  static {
    registerEntityClass(StandardPbrMaterialKind, StandardPbrMaterial);
  }

  declare readonly raw: StandardPbrMaterialRaw;

  constructor(raw: StandardPbrMaterialRaw = createStandardPbrMaterial()) {
    super(raw);
  }

  static convertPhongTo(
    phong: PhongMaterial | Readonly<PhongMaterialRaw>,
    opts?: Readonly<Partial<StandardPbrMaterialPropertiesRaw>>,
  ): StandardPbrMaterial {
    return StandardPbrMaterial.from(
      convertPhongToStandardPbrMaterial(phong instanceof Entity ? phong.raw : phong, opts),
    );
  }

  static createAluminum(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createAluminumStandardPbrMaterial(opts));
  }

  static createCarbon(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createCarbonStandardPbrMaterial(opts));
  }

  static createGold(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createGoldStandardPbrMaterial(opts));
  }

  static createIron(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createIronStandardPbrMaterial(opts));
  }

  static createMarble(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createMarbleStandardPbrMaterial(opts));
  }

  static createPlastic(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createPlasticStandardPbrMaterial(opts));
  }

  static createRubber(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createRubberStandardPbrMaterial(opts));
  }

  static createSilver(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createSilverStandardPbrMaterial(opts));
  }

  static createSkin(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createSkinStandardPbrMaterial(opts));
  }

  static createStandardPbrMaterial(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return new StandardPbrMaterial(createStandardPbrMaterial(opts));
  }

  static createWood(opts?: Readonly<Partial<StandardPbrMaterialRaw>>): StandardPbrMaterial {
    return StandardPbrMaterial.from(createWoodStandardPbrMaterial(opts));
  }

  static override from(raw: StandardPbrMaterialRaw): StandardPbrMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof StandardPbrMaterial
        ? (new Class(raw) as StandardPbrMaterial)
        : new StandardPbrMaterial(raw);
    }
    if (wrapper instanceof StandardPbrMaterial) return wrapper;
    throw new TypeError('Cannot create StandardPbrMaterial: the entity already has a different wrapper');
  }

  get alphaMap(): Texture | null {
    return this.raw.alphaMap;
  }

  set alphaMap(value: Texture | null) {
    this.raw.alphaMap = value;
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

  override get kind(): StandardPbrMaterialRaw['kind'] {
    return this.raw.kind;
  }

  get metallic(): number {
    return this.raw.metallic;
  }

  set metallic(value: number) {
    this.raw.metallic = value;
  }

  get metallicRoughnessMap(): Texture | null {
    return this.raw.metallicRoughnessMap;
  }

  set metallicRoughnessMap(value: Texture | null) {
    this.raw.metallicRoughnessMap = value;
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

  get roughness(): number {
    return this.raw.roughness;
  }

  set roughness(value: number) {
    this.raw.roughness = value;
  }
}
