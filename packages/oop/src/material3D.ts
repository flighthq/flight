import type { Kind } from '@flighthq/entity/contract';
import type {
  BlendMode,
  Material3D as Material3DRaw,
  Material3DOptions,
  MaterialAlphaMode,
} from '@flighthq/materials/contract';
import {
  createMaterial3D,
  getMaterial3DAlphaMode,
  isMaterial3DBlended,
  isMaterial3DMasked,
  isMaterial3DOpaque,
} from '@flighthq/materials/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import { Material } from './material.ts';

export class Material3D extends Material {
  declare readonly raw: Material3DRaw;

  constructor(raw: Material3DRaw) {
    super(raw);
  }

  static createMaterial3D(kind: Kind, opts?: Readonly<Material3DOptions>): Material3D {
    return new Material3D(createMaterial3D(kind, opts));
  }

  static override from(raw: Material3DRaw): Material3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Material3D
        ? (new Class(raw) as Material3D)
        : new Material3D(raw);
    }
    if (wrapper instanceof Material3D) return wrapper;
    throw new TypeError('Cannot create Material3D: the entity already has a different wrapper');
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

  getAlphaMode(): MaterialAlphaMode {
    return getMaterial3DAlphaMode(this.raw);
  }

  isBlended(): boolean {
    return isMaterial3DBlended(this.raw);
  }

  isMasked(): boolean {
    return isMaterial3DMasked(this.raw);
  }

  isOpaque(): boolean {
    return isMaterial3DOpaque(this.raw);
  }
}
