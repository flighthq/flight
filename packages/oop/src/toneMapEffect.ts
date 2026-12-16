import type { ToneMapEffect as ToneMapEffectRaw, ToneMapOperator } from '@flighthq/effects/contract';
import { createToneMapEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ToneMapEffect extends Effect {
  declare readonly raw: ToneMapEffectRaw;

  constructor(raw: ToneMapEffectRaw = createToneMapEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<ToneMapEffectRaw>, 'kind'>>): ToneMapEffect {
    return new ToneMapEffect(createToneMapEffect(options));
  }

  static override from(raw: ToneMapEffectRaw): ToneMapEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ToneMapEffect
        ? (new Class(raw) as ToneMapEffect)
        : new ToneMapEffect(raw);
    }
    if (wrapper instanceof ToneMapEffect) return wrapper;
    throw new TypeError('Cannot create ToneMapEffect: the entity already has a different wrapper');
  }

  get exposure(): number | undefined {
    return this.raw.exposure;
  }

  set exposure(value: number | undefined) {
    this.raw.exposure = value;
  }

  override get kind(): 'ToneMapEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ToneMapEffect') {
    this.raw.kind = value;
  }

  get operator(): ToneMapOperator | undefined {
    return this.raw.operator;
  }

  set operator(value: ToneMapOperator | undefined) {
    this.raw.operator = value;
  }

  get white(): number | undefined {
    return this.raw.white;
  }

  set white(value: number | undefined) {
    this.raw.white = value;
  }
}
