import type { LensDistortionEffect as LensDistortionEffectRaw } from '@flighthq/effects/contract';
import { createLensDistortionEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class LensDistortionEffect extends Effect {
  declare readonly raw: LensDistortionEffectRaw;

  constructor(raw: LensDistortionEffectRaw = createLensDistortionEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<LensDistortionEffectRaw>, 'kind'>>): LensDistortionEffect {
    return new LensDistortionEffect(createLensDistortionEffect(options));
  }

  static override from(raw: LensDistortionEffectRaw): LensDistortionEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LensDistortionEffect
        ? (new Class(raw) as LensDistortionEffect)
        : new LensDistortionEffect(raw);
    }
    if (wrapper instanceof LensDistortionEffect) return wrapper;
    throw new TypeError('Cannot create LensDistortionEffect: the entity already has a different wrapper');
  }

  get amount(): number | undefined {
    return this.raw.amount;
  }

  set amount(value: number | undefined) {
    this.raw.amount = value;
  }

  override get kind(): 'LensDistortionEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'LensDistortionEffect') {
    this.raw.kind = value;
  }

  get scale(): number | undefined {
    return this.raw.scale;
  }

  set scale(value: number | undefined) {
    this.raw.scale = value;
  }
}
