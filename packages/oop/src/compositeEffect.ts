import type { CompositeEffect as CompositeEffectRaw, CompositeOperator } from '@flighthq/effects/contract';
import { createCompositeEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CompositeEffect extends Effect {
  declare readonly raw: CompositeEffectRaw;

  constructor(raw: CompositeEffectRaw) {
    super(raw);
  }

  static create(
    operator: CompositeOperator,
    options?: Readonly<Omit<EntityWithoutRuntime<CompositeEffectRaw>, 'kind' | 'operator'>>,
  ): CompositeEffect {
    return new CompositeEffect(createCompositeEffect(operator, options));
  }

  static override from(raw: CompositeEffectRaw): CompositeEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CompositeEffect
        ? (new Class(raw) as CompositeEffect)
        : new CompositeEffect(raw);
    }
    if (wrapper instanceof CompositeEffect) return wrapper;
    throw new TypeError('Cannot create CompositeEffect: the entity already has a different wrapper');
  }

  get backdropKey(): string | undefined {
    return this.raw.backdropKey;
  }

  set backdropKey(value: string | undefined) {
    this.raw.backdropKey = value;
  }

  override get kind(): 'CompositeEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'CompositeEffect') {
    this.raw.kind = value;
  }

  get operator(): CompositeOperator {
    return this.raw.operator;
  }

  set operator(value: CompositeOperator) {
    this.raw.operator = value;
  }
}
