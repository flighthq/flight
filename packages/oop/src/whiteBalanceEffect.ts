import type { WhiteBalanceEffect as WhiteBalanceEffectRaw } from '@flighthq/effects/contract';
import { createWhiteBalanceEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class WhiteBalanceEffect extends Effect {
  declare readonly raw: WhiteBalanceEffectRaw;

  constructor(raw: WhiteBalanceEffectRaw = createWhiteBalanceEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<WhiteBalanceEffectRaw>, 'kind'>>): WhiteBalanceEffect {
    return new WhiteBalanceEffect(createWhiteBalanceEffect(options));
  }

  static override from(raw: WhiteBalanceEffectRaw): WhiteBalanceEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof WhiteBalanceEffect
        ? (new Class(raw) as WhiteBalanceEffect)
        : new WhiteBalanceEffect(raw);
    }
    if (wrapper instanceof WhiteBalanceEffect) return wrapper;
    throw new TypeError('Cannot create WhiteBalanceEffect: the entity already has a different wrapper');
  }

  override get kind(): 'WhiteBalanceEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'WhiteBalanceEffect') {
    this.raw.kind = value;
  }

  get temperature(): number | undefined {
    return this.raw.temperature;
  }

  set temperature(value: number | undefined) {
    this.raw.temperature = value;
  }

  get tint(): number | undefined {
    return this.raw.tint;
  }

  set tint(value: number | undefined) {
    this.raw.tint = value;
  }
}
