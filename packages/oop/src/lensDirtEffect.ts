import type { LensDirtEffect as LensDirtEffectRaw } from '@flighthq/effects/contract';
import { createLensDirtEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class LensDirtEffect extends Effect {
  declare readonly raw: LensDirtEffectRaw;

  constructor(raw: LensDirtEffectRaw = createLensDirtEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<LensDirtEffectRaw>, 'kind'>>): LensDirtEffect {
    return new LensDirtEffect(createLensDirtEffect(options));
  }

  static override from(raw: LensDirtEffectRaw): LensDirtEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LensDirtEffect
        ? (new Class(raw) as LensDirtEffect)
        : new LensDirtEffect(raw);
    }
    if (wrapper instanceof LensDirtEffect) return wrapper;
    throw new TypeError('Cannot create LensDirtEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'LensDirtEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'LensDirtEffect') {
    this.raw.kind = value;
  }

  get seed(): number | undefined {
    return this.raw.seed;
  }

  set seed(value: number | undefined) {
    this.raw.seed = value;
  }

  get threshold(): number | undefined {
    return this.raw.threshold;
  }

  set threshold(value: number | undefined) {
    this.raw.threshold = value;
  }
}
