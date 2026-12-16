import type { SsrEffect as SsrEffectRaw } from '@flighthq/effects/contract';
import { createSsrEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SsrEffect extends Effect {
  declare readonly raw: SsrEffectRaw;

  constructor(raw: SsrEffectRaw = createSsrEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<SsrEffectRaw>, 'kind'>>): SsrEffect {
    return new SsrEffect(createSsrEffect(options));
  }

  static override from(raw: SsrEffectRaw): SsrEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SsrEffect
        ? (new Class(raw) as SsrEffect)
        : new SsrEffect(raw);
    }
    if (wrapper instanceof SsrEffect) return wrapper;
    throw new TypeError('Cannot create SsrEffect: the entity already has a different wrapper');
  }

  override get kind(): 'SsrEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'SsrEffect') {
    this.raw.kind = value;
  }

  get maxDistance(): number | undefined {
    return this.raw.maxDistance;
  }

  set maxDistance(value: number | undefined) {
    this.raw.maxDistance = value;
  }

  get resolution(): number | undefined {
    return this.raw.resolution;
  }

  set resolution(value: number | undefined) {
    this.raw.resolution = value;
  }

  get steps(): number | undefined {
    return this.raw.steps;
  }

  set steps(value: number | undefined) {
    this.raw.steps = value;
  }
}
