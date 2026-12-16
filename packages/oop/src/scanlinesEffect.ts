import type { ScanlinesEffect as ScanlinesEffectRaw } from '@flighthq/effects/contract';
import { createScanlinesEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ScanlinesEffect extends Effect {
  declare readonly raw: ScanlinesEffectRaw;

  constructor(raw: ScanlinesEffectRaw = createScanlinesEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<ScanlinesEffectRaw>, 'kind'>>): ScanlinesEffect {
    return new ScanlinesEffect(createScanlinesEffect(options));
  }

  static override from(raw: ScanlinesEffectRaw): ScanlinesEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ScanlinesEffect
        ? (new Class(raw) as ScanlinesEffect)
        : new ScanlinesEffect(raw);
    }
    if (wrapper instanceof ScanlinesEffect) return wrapper;
    throw new TypeError('Cannot create ScanlinesEffect: the entity already has a different wrapper');
  }

  get count(): number | undefined {
    return this.raw.count;
  }

  set count(value: number | undefined) {
    this.raw.count = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'ScanlinesEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ScanlinesEffect') {
    this.raw.kind = value;
  }
}
