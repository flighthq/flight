import type { VolumetricLightEffect as VolumetricLightEffectRaw } from '@flighthq/effects/contract';
import { createVolumetricLightEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class VolumetricLightEffect extends Effect {
  declare readonly raw: VolumetricLightEffectRaw;

  constructor(raw: VolumetricLightEffectRaw = createVolumetricLightEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<VolumetricLightEffectRaw>, 'kind'>>,
  ): VolumetricLightEffect {
    return new VolumetricLightEffect(createVolumetricLightEffect(options));
  }

  static override from(raw: VolumetricLightEffectRaw): VolumetricLightEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof VolumetricLightEffect
        ? (new Class(raw) as VolumetricLightEffect)
        : new VolumetricLightEffect(raw);
    }
    if (wrapper instanceof VolumetricLightEffect) return wrapper;
    throw new TypeError('Cannot create VolumetricLightEffect: the entity already has a different wrapper');
  }

  get density(): number | undefined {
    return this.raw.density;
  }

  set density(value: number | undefined) {
    this.raw.density = value;
  }

  override get kind(): 'VolumetricLightEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'VolumetricLightEffect') {
    this.raw.kind = value;
  }

  get lightColor(): number | undefined {
    return this.raw.lightColor;
  }

  set lightColor(value: number | undefined) {
    this.raw.lightColor = value;
  }

  get lightX(): number | undefined {
    return this.raw.lightX;
  }

  set lightX(value: number | undefined) {
    this.raw.lightX = value;
  }

  get lightY(): number | undefined {
    return this.raw.lightY;
  }

  set lightY(value: number | undefined) {
    this.raw.lightY = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }

  get scattering(): number | undefined {
    return this.raw.scattering;
  }

  set scattering(value: number | undefined) {
    this.raw.scattering = value;
  }
}
