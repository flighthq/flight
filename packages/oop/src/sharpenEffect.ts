import type { SharpenEffect as SharpenEffectRaw } from '@flighthq/effects/contract';
import { createSharpenEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SharpenEffect extends Effect {
  declare readonly raw: SharpenEffectRaw;

  constructor(raw: SharpenEffectRaw = createSharpenEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<SharpenEffectRaw>, 'kind'>>): SharpenEffect {
    return new SharpenEffect(createSharpenEffect(options));
  }

  static override from(raw: SharpenEffectRaw): SharpenEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SharpenEffect
        ? (new Class(raw) as SharpenEffect)
        : new SharpenEffect(raw);
    }
    if (wrapper instanceof SharpenEffect) return wrapper;
    throw new TypeError('Cannot create SharpenEffect: the entity already has a different wrapper');
  }

  get amount(): number | undefined {
    return this.raw.amount;
  }

  set amount(value: number | undefined) {
    this.raw.amount = value;
  }

  override get kind(): 'SharpenEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'SharpenEffect') {
    this.raw.kind = value;
  }
}
