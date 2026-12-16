import type { MotionBlurEffect as MotionBlurEffectRaw } from '@flighthq/effects/contract';
import { createMotionBlurEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class MotionBlurEffect extends Effect {
  declare readonly raw: MotionBlurEffectRaw;

  constructor(raw: MotionBlurEffectRaw = createMotionBlurEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<MotionBlurEffectRaw>, 'kind'>>): MotionBlurEffect {
    return new MotionBlurEffect(createMotionBlurEffect(options));
  }

  static override from(raw: MotionBlurEffectRaw): MotionBlurEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof MotionBlurEffect
        ? (new Class(raw) as MotionBlurEffect)
        : new MotionBlurEffect(raw);
    }
    if (wrapper instanceof MotionBlurEffect) return wrapper;
    throw new TypeError('Cannot create MotionBlurEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'MotionBlurEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'MotionBlurEffect') {
    this.raw.kind = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }
}
