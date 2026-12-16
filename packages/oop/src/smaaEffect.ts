import type { SmaaEffect as SmaaEffectRaw } from '@flighthq/effects/contract';
import { createSmaaEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SmaaEffect extends Effect {
  declare readonly raw: SmaaEffectRaw;

  constructor(raw: SmaaEffectRaw = createSmaaEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<SmaaEffectRaw>, 'kind'>>): SmaaEffect {
    return new SmaaEffect(createSmaaEffect(options));
  }

  static override from(raw: SmaaEffectRaw): SmaaEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SmaaEffect
        ? (new Class(raw) as SmaaEffect)
        : new SmaaEffect(raw);
    }
    if (wrapper instanceof SmaaEffect) return wrapper;
    throw new TypeError('Cannot create SmaaEffect: the entity already has a different wrapper');
  }

  override get kind(): 'SmaaEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'SmaaEffect') {
    this.raw.kind = value;
  }

  get threshold(): number | undefined {
    return this.raw.threshold;
  }

  set threshold(value: number | undefined) {
    this.raw.threshold = value;
  }
}
