import type { DirectionalBlurEffect as DirectionalBlurEffectRaw } from '@flighthq/effects/contract';
import { createDirectionalBlurEffect, getDirectionalBlurEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class DirectionalBlurEffect extends Effect {
  declare readonly raw: DirectionalBlurEffectRaw;

  constructor(raw: DirectionalBlurEffectRaw = createDirectionalBlurEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<DirectionalBlurEffectRaw>, 'kind'>>,
  ): DirectionalBlurEffect {
    return new DirectionalBlurEffect(createDirectionalBlurEffect(options));
  }

  static override from(raw: DirectionalBlurEffectRaw): DirectionalBlurEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DirectionalBlurEffect
        ? (new Class(raw) as DirectionalBlurEffect)
        : new DirectionalBlurEffect(raw);
    }
    if (wrapper instanceof DirectionalBlurEffect) return wrapper;
    throw new TypeError('Cannot create DirectionalBlurEffect: the entity already has a different wrapper');
  }

  get angle(): number | undefined {
    return this.raw.angle;
  }

  set angle(value: number | undefined) {
    this.raw.angle = value;
  }

  override get kind(): 'DirectionalBlurEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'DirectionalBlurEffect') {
    this.raw.kind = value;
  }

  get length(): number | undefined {
    return this.raw.length;
  }

  set length(value: number | undefined) {
    this.raw.length = value;
  }

  get padding(): EffectPadding {
    return getDirectionalBlurEffectPadding(this.raw);
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }
}
