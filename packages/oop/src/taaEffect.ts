import type { TaaEffect as TaaEffectRaw } from '@flighthq/effects/contract';
import { createTaaEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class TaaEffect extends Effect {
  declare readonly raw: TaaEffectRaw;

  constructor(raw: TaaEffectRaw = createTaaEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<TaaEffectRaw>, 'kind'>>): TaaEffect {
    return new TaaEffect(createTaaEffect(options));
  }

  static override from(raw: TaaEffectRaw): TaaEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TaaEffect
        ? (new Class(raw) as TaaEffect)
        : new TaaEffect(raw);
    }
    if (wrapper instanceof TaaEffect) return wrapper;
    throw new TypeError('Cannot create TaaEffect: the entity already has a different wrapper');
  }

  get feedback(): number | undefined {
    return this.raw.feedback;
  }

  set feedback(value: number | undefined) {
    this.raw.feedback = value;
  }

  override get kind(): 'TaaEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'TaaEffect') {
    this.raw.kind = value;
  }
}
