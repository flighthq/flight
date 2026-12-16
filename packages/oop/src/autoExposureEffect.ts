import type { AutoExposureEffect as AutoExposureEffectRaw } from '@flighthq/effects/contract';
import { createAutoExposureEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class AutoExposureEffect extends Effect {
  declare readonly raw: AutoExposureEffectRaw;

  constructor(raw: AutoExposureEffectRaw = createAutoExposureEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<AutoExposureEffectRaw>, 'kind'>>): AutoExposureEffect {
    return new AutoExposureEffect(createAutoExposureEffect(options));
  }

  static override from(raw: AutoExposureEffectRaw): AutoExposureEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof AutoExposureEffect
        ? (new Class(raw) as AutoExposureEffect)
        : new AutoExposureEffect(raw);
    }
    if (wrapper instanceof AutoExposureEffect) return wrapper;
    throw new TypeError('Cannot create AutoExposureEffect: the entity already has a different wrapper');
  }

  get adaptationSpeed(): number | undefined {
    return this.raw.adaptationSpeed;
  }

  set adaptationSpeed(value: number | undefined) {
    this.raw.adaptationSpeed = value;
  }

  get exposureCompensation(): number | undefined {
    return this.raw.exposureCompensation;
  }

  set exposureCompensation(value: number | undefined) {
    this.raw.exposureCompensation = value;
  }

  override get kind(): 'AutoExposureEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'AutoExposureEffect') {
    this.raw.kind = value;
  }

  get maxExposure(): number | undefined {
    return this.raw.maxExposure;
  }

  set maxExposure(value: number | undefined) {
    this.raw.maxExposure = value;
  }

  get minExposure(): number | undefined {
    return this.raw.minExposure;
  }

  set minExposure(value: number | undefined) {
    this.raw.minExposure = value;
  }
}
