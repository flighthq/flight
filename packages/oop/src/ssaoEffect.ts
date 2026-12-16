import type { SsaoEffect as SsaoEffectRaw } from '@flighthq/effects/contract';
import { createSsaoEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SsaoEffect extends Effect {
  declare readonly raw: SsaoEffectRaw;

  constructor(raw: SsaoEffectRaw = createSsaoEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<SsaoEffectRaw>, 'kind'>>): SsaoEffect {
    return new SsaoEffect(createSsaoEffect(options));
  }

  static override from(raw: SsaoEffectRaw): SsaoEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SsaoEffect
        ? (new Class(raw) as SsaoEffect)
        : new SsaoEffect(raw);
    }
    if (wrapper instanceof SsaoEffect) return wrapper;
    throw new TypeError('Cannot create SsaoEffect: the entity already has a different wrapper');
  }

  get bias(): number | undefined {
    return this.raw.bias;
  }

  set bias(value: number | undefined) {
    this.raw.bias = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'SsaoEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'SsaoEffect') {
    this.raw.kind = value;
  }

  get radius(): number | undefined {
    return this.raw.radius;
  }

  set radius(value: number | undefined) {
    this.raw.radius = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }
}
