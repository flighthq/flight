import type { FxaaEffect as FxaaEffectRaw } from '@flighthq/effects/contract';
import { createFxaaEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class FxaaEffect extends Effect {
  declare readonly raw: FxaaEffectRaw;

  constructor(raw: FxaaEffectRaw = createFxaaEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<FxaaEffectRaw>, 'kind'>>): FxaaEffect {
    return new FxaaEffect(createFxaaEffect(options));
  }

  static override from(raw: FxaaEffectRaw): FxaaEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FxaaEffect
        ? (new Class(raw) as FxaaEffect)
        : new FxaaEffect(raw);
    }
    if (wrapper instanceof FxaaEffect) return wrapper;
    throw new TypeError('Cannot create FxaaEffect: the entity already has a different wrapper');
  }

  get edgeThreshold(): number | undefined {
    return this.raw.edgeThreshold;
  }

  set edgeThreshold(value: number | undefined) {
    this.raw.edgeThreshold = value;
  }

  override get kind(): 'FxaaEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'FxaaEffect') {
    this.raw.kind = value;
  }

  get subpixel(): number | undefined {
    return this.raw.subpixel;
  }

  set subpixel(value: number | undefined) {
    this.raw.subpixel = value;
  }
}
