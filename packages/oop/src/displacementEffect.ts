import type { DisplacementEffect as DisplacementEffectRaw } from '@flighthq/effects/contract';
import { createDisplacementEffect, getDisplacementEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class DisplacementEffect extends Effect {
  declare readonly raw: DisplacementEffectRaw;

  constructor(raw: DisplacementEffectRaw = createDisplacementEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<DisplacementEffectRaw>, 'kind'>>): DisplacementEffect {
    return new DisplacementEffect(createDisplacementEffect(options));
  }

  static override from(raw: DisplacementEffectRaw): DisplacementEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DisplacementEffect
        ? (new Class(raw) as DisplacementEffect)
        : new DisplacementEffect(raw);
    }
    if (wrapper instanceof DisplacementEffect) return wrapper;
    throw new TypeError('Cannot create DisplacementEffect: the entity already has a different wrapper');
  }

  get frequency(): number | undefined {
    return this.raw.frequency;
  }

  set frequency(value: number | undefined) {
    this.raw.frequency = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'DisplacementEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'DisplacementEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getDisplacementEffectPadding(this.raw);
  }

  get seed(): number | undefined {
    return this.raw.seed;
  }

  set seed(value: number | undefined) {
    this.raw.seed = value;
  }
}
