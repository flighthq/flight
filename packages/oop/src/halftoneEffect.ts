import type { HalftoneEffect as HalftoneEffectRaw } from '@flighthq/effects/contract';
import { createHalftoneEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class HalftoneEffect extends Effect {
  declare readonly raw: HalftoneEffectRaw;

  constructor(raw: HalftoneEffectRaw = createHalftoneEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<HalftoneEffectRaw>, 'kind'>>): HalftoneEffect {
    return new HalftoneEffect(createHalftoneEffect(options));
  }

  static override from(raw: HalftoneEffectRaw): HalftoneEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof HalftoneEffect
        ? (new Class(raw) as HalftoneEffect)
        : new HalftoneEffect(raw);
    }
    if (wrapper instanceof HalftoneEffect) return wrapper;
    throw new TypeError('Cannot create HalftoneEffect: the entity already has a different wrapper');
  }

  get angle(): number | undefined {
    return this.raw.angle;
  }

  set angle(value: number | undefined) {
    this.raw.angle = value;
  }

  override get kind(): 'HalftoneEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'HalftoneEffect') {
    this.raw.kind = value;
  }

  get scale(): number | undefined {
    return this.raw.scale;
  }

  set scale(value: number | undefined) {
    this.raw.scale = value;
  }
}
