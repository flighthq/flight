import type { BarrelDistortionEffect as BarrelDistortionEffectRaw } from '@flighthq/effects/contract';
import { createBarrelDistortionEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BarrelDistortionEffect extends Effect {
  declare readonly raw: BarrelDistortionEffectRaw;

  constructor(raw: BarrelDistortionEffectRaw = createBarrelDistortionEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<BarrelDistortionEffectRaw>, 'kind'>>,
  ): BarrelDistortionEffect {
    return new BarrelDistortionEffect(createBarrelDistortionEffect(options));
  }

  static override from(raw: BarrelDistortionEffectRaw): BarrelDistortionEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BarrelDistortionEffect
        ? (new Class(raw) as BarrelDistortionEffect)
        : new BarrelDistortionEffect(raw);
    }
    if (wrapper instanceof BarrelDistortionEffect) return wrapper;
    throw new TypeError('Cannot create BarrelDistortionEffect: the entity already has a different wrapper');
  }

  get amount(): number | undefined {
    return this.raw.amount;
  }

  set amount(value: number | undefined) {
    this.raw.amount = value;
  }

  override get kind(): 'BarrelDistortionEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BarrelDistortionEffect') {
    this.raw.kind = value;
  }

  get scale(): number | undefined {
    return this.raw.scale;
  }

  set scale(value: number | undefined) {
    this.raw.scale = value;
  }
}
