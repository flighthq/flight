import type { RadialBlurEffect as RadialBlurEffectRaw } from '@flighthq/effects/contract';
import { createRadialBlurEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class RadialBlurEffect extends Effect {
  declare readonly raw: RadialBlurEffectRaw;

  constructor(raw: RadialBlurEffectRaw = createRadialBlurEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<RadialBlurEffectRaw>, 'kind'>>): RadialBlurEffect {
    return new RadialBlurEffect(createRadialBlurEffect(options));
  }

  static override from(raw: RadialBlurEffectRaw): RadialBlurEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RadialBlurEffect
        ? (new Class(raw) as RadialBlurEffect)
        : new RadialBlurEffect(raw);
    }
    if (wrapper instanceof RadialBlurEffect) return wrapper;
    throw new TypeError('Cannot create RadialBlurEffect: the entity already has a different wrapper');
  }

  get centerX(): number | undefined {
    return this.raw.centerX;
  }

  set centerX(value: number | undefined) {
    this.raw.centerX = value;
  }

  get centerY(): number | undefined {
    return this.raw.centerY;
  }

  set centerY(value: number | undefined) {
    this.raw.centerY = value;
  }

  override get kind(): 'RadialBlurEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'RadialBlurEffect') {
    this.raw.kind = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }
}
