import type { Bitmap as BitmapRaw } from '@flighthq/bitmap/contract';
import type { CustomShaderEffect as CustomShaderEffectRaw } from '@flighthq/effects/contract';
import {
  createCustomShaderEffect,
  setCustomShaderEffectBitmapInput,
  setCustomShaderEffectBitmapInputFlipY,
  setCustomShaderEffectBlend,
  setCustomShaderEffectChainInput,
  setCustomShaderEffectInputSampling,
} from '@flighthq/effects/contract';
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

  get bitmapInputOrientations(): Readonly<Record<string, 'flip-y'>> | undefined {
    return this.raw.bitmapInputOrientations;
  }

  set bitmapInputOrientations(value: Readonly<Record<string, 'flip-y'>> | undefined) {
    this.raw.bitmapInputOrientations = value;
  }

  get bitmapInputs(): Readonly<Record<string, BitmapRaw>> | undefined {
    return this.raw.bitmapInputs;
  }

  set bitmapInputs(value: Readonly<Record<string, BitmapRaw>> | undefined) {
    this.raw.bitmapInputs = value;
  }

  get blendPreset():
    | 'replace'
    | 'premul'
    | 'add'
    | 'erase'
    | 'normal'
    | 'premultiplied-alpha'
    | 'straight-alpha'
    | 'multiply'
    | 'screen'
    | 'darken'
    | 'lighten'
    | 'subtract'
    | undefined {
    return this.raw.blendPreset;
  }

  set blendPreset(
    value:
      | 'replace'
      | 'premul'
      | 'add'
      | 'erase'
      | 'normal'
      | 'premultiplied-alpha'
      | 'straight-alpha'
      | 'multiply'
      | 'screen'
      | 'darken'
      | 'lighten'
      | 'subtract'
      | undefined,
  ) {
    this.raw.blendPreset = value;
  }

  get chainInputs(): Readonly<Record<string, string>> | undefined {
    return this.raw.chainInputs;
  }

  set chainInputs(value: Readonly<Record<string, string>> | undefined) {
    this.raw.chainInputs = value;
  }

  get inputAddressModes(): Readonly<Record<string, 'clamp-to-edge' | 'repeat' | 'mirror-repeat'>> | undefined {
    return this.raw.inputAddressModes;
  }

  set inputAddressModes(value: Readonly<Record<string, 'clamp-to-edge' | 'repeat' | 'mirror-repeat'>> | undefined) {
    this.raw.inputAddressModes = value;
  }

  get inputFilters(): Readonly<Record<string, 'linear' | 'nearest'>> | undefined {
    return this.raw.inputFilters;
  }

  set inputFilters(value: Readonly<Record<string, 'linear' | 'nearest'>> | undefined) {
    this.raw.inputFilters = value;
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

  /** Reverse the rows of one bitmap sampler without changing the original or any chain input. */
  setBitmapInputFlipY(name: string, flipY: boolean): this {
    setCustomShaderEffectBitmapInputFlipY(this.raw, name, flipY);
    return this;
  }

  /** Empty restores the backend default. */
  setBlend(preset: string): boolean {
    return setCustomShaderEffectBlend(this.raw, preset);
  }

  /** An empty step selects the original chain source. Otherwise use an earlier step name. */
  setChainInput(name: string, step: string): this {
    setCustomShaderEffectChainInput(this.raw, name, step);
    return this;
  }

  /** Empty name selects the primary input. Empty values remove the corresponding override. */
  setInputSampling(name: string, filter: string, addressMode: string): boolean {
    return setCustomShaderEffectInputSampling(this.raw, name, filter, addressMode);
  }
}
