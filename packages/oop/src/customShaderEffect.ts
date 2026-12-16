import type { Bitmap as BitmapRaw } from '@flighthq/bitmap/contract';
import type { CustomShaderEffect as CustomShaderEffectRaw } from '@flighthq/effects/contract';
import { createCustomShaderEffect, setCustomShaderEffectBitmapInput } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import type { Bitmap } from './bitmap.ts';
import { Effect } from './effect.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CustomShaderEffect extends Effect {
  declare readonly raw: CustomShaderEffectRaw;

  constructor(raw: CustomShaderEffectRaw) {
    super(raw);
  }

  static create(options: Readonly<Omit<EntityWithoutRuntime<CustomShaderEffectRaw>, 'kind'>>): CustomShaderEffect {
    return new CustomShaderEffect(createCustomShaderEffect(options));
  }

  static override from(raw: CustomShaderEffectRaw): CustomShaderEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CustomShaderEffect
        ? (new Class(raw) as CustomShaderEffect)
        : new CustomShaderEffect(raw);
    }
    if (wrapper instanceof CustomShaderEffect) return wrapper;
    throw new TypeError('Cannot create CustomShaderEffect: the entity already has a different wrapper');
  }

  get bitmapInputs(): Readonly<Record<string, BitmapRaw>> | undefined {
    return this.raw.bitmapInputs;
  }

  set bitmapInputs(value: Readonly<Record<string, BitmapRaw>> | undefined) {
    this.raw.bitmapInputs = value;
  }

  override get kind(): 'CustomShaderEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'CustomShaderEffect') {
    this.raw.kind = value;
  }

  get shaderKey(): string {
    return this.raw.shaderKey;
  }

  set shaderKey(value: string) {
    this.raw.shaderKey = value;
  }

  get uniforms(): Readonly<Record<string, number | number[]>> | undefined {
    return this.raw.uniforms;
  }

  set uniforms(value: Readonly<Record<string, number | number[]>> | undefined) {
    this.raw.uniforms = value;
  }

  setBitmapInput(name: string, bitmap: Bitmap | BitmapRaw): this {
    setCustomShaderEffectBitmapInput(this.raw, name, bitmap instanceof Entity ? bitmap.raw : bitmap);
    return this;
  }
}
