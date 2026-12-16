import type {
  SpecularGlossinessPbrMaterial as SpecularGlossinessPbrMaterialRaw,
  StandardPbrMaterialProperties as StandardPbrMaterialPropertiesRaw,
} from '@flighthq/materials/contract';
import {
  clampStandardPbrMaterialProperties,
  convertSpecularGlossinessToStandardPbr,
  createStandardPbrMaterialProperties,
} from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { SpecularGlossinessPbrMaterial } from './specularGlossinessPbrMaterial.ts';

export class StandardPbrMaterialProperties extends Entity {
  declare readonly raw: StandardPbrMaterialPropertiesRaw;

  constructor(raw: StandardPbrMaterialPropertiesRaw = createStandardPbrMaterialProperties()) {
    super(raw);
  }

  static create(opts?: Readonly<Partial<StandardPbrMaterialPropertiesRaw>>): StandardPbrMaterialProperties {
    return new StandardPbrMaterialProperties(createStandardPbrMaterialProperties(opts));
  }

  static override from(raw: StandardPbrMaterialPropertiesRaw): StandardPbrMaterialProperties {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new StandardPbrMaterialProperties(raw);
    if (wrapper instanceof StandardPbrMaterialProperties) return wrapper;
    throw new TypeError('Cannot create StandardPbrMaterialProperties: the entity already has a different wrapper');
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

  clamp(): StandardPbrMaterialProperties {
    return StandardPbrMaterialProperties.from(clampStandardPbrMaterialProperties(this.raw));
  }

  convertSpecularGlossinessTo(
    source: SpecularGlossinessPbrMaterial | Readonly<SpecularGlossinessPbrMaterialRaw>,
  ): this {
    convertSpecularGlossinessToStandardPbr(this.raw, source instanceof Entity ? source.raw : source);
    return this;
  }
}
