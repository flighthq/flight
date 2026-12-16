import type { VignetteEffect as VignetteEffectRaw } from '@flighthq/effects/contract';
import { createVignetteEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class VignetteEffect extends Effect {
  declare readonly raw: VignetteEffectRaw;

  constructor(raw: VignetteEffectRaw = createVignetteEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<VignetteEffectRaw>, 'kind'>>): VignetteEffect {
    return new VignetteEffect(createVignetteEffect(options));
  }

  static override from(raw: VignetteEffectRaw): VignetteEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof VignetteEffect
        ? (new Class(raw) as VignetteEffect)
        : new VignetteEffect(raw);
    }
    if (wrapper instanceof VignetteEffect) return wrapper;
    throw new TypeError('Cannot create VignetteEffect: the entity already has a different wrapper');
  }

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'VignetteEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'VignetteEffect') {
    this.raw.kind = value;
  }

  get radius(): number | undefined {
    return this.raw.radius;
  }

  set radius(value: number | undefined) {
    this.raw.radius = value;
  }

  get softness(): number | undefined {
    return this.raw.softness;
  }

  set softness(value: number | undefined) {
    this.raw.softness = value;
  }
}
