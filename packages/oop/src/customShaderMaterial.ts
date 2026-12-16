import type {
  BlendMode,
  CustomShaderMaterial as CustomShaderMaterialRaw,
  MaterialAlphaMode,
} from '@flighthq/materials/contract';
import { CustomShaderMaterialKind, createCustomShaderMaterial } from '@flighthq/materials/contract';
import type { Texture } from '@flighthq/texture/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Material } from './material.ts';

export class CustomShaderMaterial extends Material {
  static {
    registerEntityClass(CustomShaderMaterialKind, CustomShaderMaterial);
  }

  declare readonly raw: CustomShaderMaterialRaw;

  constructor(raw: CustomShaderMaterialRaw = createCustomShaderMaterial()) {
    super(raw);
  }

  static createCustomShaderMaterial(opts?: Readonly<Partial<CustomShaderMaterialRaw>>): CustomShaderMaterial {
    return new CustomShaderMaterial(createCustomShaderMaterial(opts));
  }

  static override from(raw: CustomShaderMaterialRaw): CustomShaderMaterial {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CustomShaderMaterial
        ? (new Class(raw) as CustomShaderMaterial)
        : new CustomShaderMaterial(raw);
    }
    if (wrapper instanceof CustomShaderMaterial) return wrapper;
    throw new TypeError('Cannot create CustomShaderMaterial: the entity already has a different wrapper');
  }

  get alphaCutoff(): number {
    return this.raw.alphaCutoff;
  }

  set alphaCutoff(value: number) {
    this.raw.alphaCutoff = value;
  }

  get alphaMode(): MaterialAlphaMode {
    return this.raw.alphaMode;
  }

  set alphaMode(value: MaterialAlphaMode) {
    this.raw.alphaMode = value;
  }

  get blendMode(): BlendMode {
    return this.raw.blendMode;
  }

  set blendMode(value: BlendMode) {
    this.raw.blendMode = value;
  }

  get doubleSided(): boolean {
    return this.raw.doubleSided;
  }

  set doubleSided(value: boolean) {
    this.raw.doubleSided = value;
  }

  override get kind(): 'CustomShaderMaterial' {
    return this.raw.kind;
  }

  override set kind(value: 'CustomShaderMaterial') {
    this.raw.kind = value;
  }

  get shaderKey(): string {
    return this.raw.shaderKey;
  }

  set shaderKey(value: string) {
    this.raw.shaderKey = value;
  }

  get textures(): Record<string, Texture> | null {
    return this.raw.textures;
  }

  set textures(value: Record<string, Texture> | null) {
    this.raw.textures = value;
  }

  get uniforms(): Record<string, number | number[]> | null {
    return this.raw.uniforms;
  }

  set uniforms(value: Record<string, number | number[]> | null) {
    this.raw.uniforms = value;
  }
}
