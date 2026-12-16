import type { BokehDepthOfFieldEffect as BokehDepthOfFieldEffectRaw } from '@flighthq/effects/contract';
import { createBokehDepthOfFieldEffect, getBokehDepthOfFieldEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BokehDepthOfFieldEffect extends Effect {
  declare readonly raw: BokehDepthOfFieldEffectRaw;

  constructor(raw: BokehDepthOfFieldEffectRaw = createBokehDepthOfFieldEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<BokehDepthOfFieldEffectRaw>, 'kind'>>,
  ): BokehDepthOfFieldEffect {
    return new BokehDepthOfFieldEffect(createBokehDepthOfFieldEffect(options));
  }

  static override from(raw: BokehDepthOfFieldEffectRaw): BokehDepthOfFieldEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BokehDepthOfFieldEffect
        ? (new Class(raw) as BokehDepthOfFieldEffect)
        : new BokehDepthOfFieldEffect(raw);
    }
    if (wrapper instanceof BokehDepthOfFieldEffect) return wrapper;
    throw new TypeError('Cannot create BokehDepthOfFieldEffect: the entity already has a different wrapper');
  }

  get focusDistance(): number | undefined {
    return this.raw.focusDistance;
  }

  set focusDistance(value: number | undefined) {
    this.raw.focusDistance = value;
  }

  get focusRange(): number | undefined {
    return this.raw.focusRange;
  }

  set focusRange(value: number | undefined) {
    this.raw.focusRange = value;
  }

  override get kind(): 'BokehDepthOfFieldEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BokehDepthOfFieldEffect') {
    this.raw.kind = value;
  }

  get maxBlur(): number | undefined {
    return this.raw.maxBlur;
  }

  set maxBlur(value: number | undefined) {
    this.raw.maxBlur = value;
  }

  get padding(): EffectPadding {
    return getBokehDepthOfFieldEffectPadding(this.raw);
  }
}
