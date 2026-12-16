import type { DitherEffect as DitherEffectRaw } from '@flighthq/effects/contract';
import { createDitherEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class DitherEffect extends Effect {
  declare readonly raw: DitherEffectRaw;

  constructor(raw: DitherEffectRaw = createDitherEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<DitherEffectRaw>, 'kind'>>): DitherEffect {
    return new DitherEffect(createDitherEffect(options));
  }

  static override from(raw: DitherEffectRaw): DitherEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DitherEffect
        ? (new Class(raw) as DitherEffect)
        : new DitherEffect(raw);
    }
    if (wrapper instanceof DitherEffect) return wrapper;
    throw new TypeError('Cannot create DitherEffect: the entity already has a different wrapper');
  }

  override get kind(): 'DitherEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'DitherEffect') {
    this.raw.kind = value;
  }

  get levels(): number | undefined {
    return this.raw.levels;
  }

  set levels(value: number | undefined) {
    this.raw.levels = value;
  }
}
