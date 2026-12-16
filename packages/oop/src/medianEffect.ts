import type { MedianEffect as MedianEffectRaw } from '@flighthq/effects/contract';
import { createMedianEffect, getMedianEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class MedianEffect extends Effect {
  declare readonly raw: MedianEffectRaw;

  constructor(raw: MedianEffectRaw = createMedianEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<MedianEffectRaw>, 'kind'>>): MedianEffect {
    return new MedianEffect(createMedianEffect(options));
  }

  static override from(raw: MedianEffectRaw): MedianEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof MedianEffect
        ? (new Class(raw) as MedianEffect)
        : new MedianEffect(raw);
    }
    if (wrapper instanceof MedianEffect) return wrapper;
    throw new TypeError('Cannot create MedianEffect: the entity already has a different wrapper');
  }

  override get kind(): 'MedianEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'MedianEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getMedianEffectPadding(this.raw);
  }

  get radius(): number | undefined {
    return this.raw.radius;
  }

  set radius(value: number | undefined) {
    this.raw.radius = value;
  }
}
