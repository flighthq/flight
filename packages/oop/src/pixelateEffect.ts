import type { PixelateEffect as PixelateEffectRaw } from '@flighthq/effects/contract';
import { createPixelateEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PixelateEffect extends Effect {
  declare readonly raw: PixelateEffectRaw;

  constructor(raw: PixelateEffectRaw = createPixelateEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<PixelateEffectRaw>, 'kind'>>): PixelateEffect {
    return new PixelateEffect(createPixelateEffect(options));
  }

  static override from(raw: PixelateEffectRaw): PixelateEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PixelateEffect
        ? (new Class(raw) as PixelateEffect)
        : new PixelateEffect(raw);
    }
    if (wrapper instanceof PixelateEffect) return wrapper;
    throw new TypeError('Cannot create PixelateEffect: the entity already has a different wrapper');
  }

  override get kind(): 'PixelateEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'PixelateEffect') {
    this.raw.kind = value;
  }

  get size(): number | undefined {
    return this.raw.size;
  }

  set size(value: number | undefined) {
    this.raw.size = value;
  }
}
