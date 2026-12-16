import type { PosterizeEffect as PosterizeEffectRaw } from '@flighthq/effects/contract';
import { createPosterizeEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PosterizeEffect extends Effect {
  declare readonly raw: PosterizeEffectRaw;

  constructor(raw: PosterizeEffectRaw = createPosterizeEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<PosterizeEffectRaw>, 'kind'>>): PosterizeEffect {
    return new PosterizeEffect(createPosterizeEffect(options));
  }

  static override from(raw: PosterizeEffectRaw): PosterizeEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PosterizeEffect
        ? (new Class(raw) as PosterizeEffect)
        : new PosterizeEffect(raw);
    }
    if (wrapper instanceof PosterizeEffect) return wrapper;
    throw new TypeError('Cannot create PosterizeEffect: the entity already has a different wrapper');
  }

  override get kind(): 'PosterizeEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'PosterizeEffect') {
    this.raw.kind = value;
  }

  get levels(): number | undefined {
    return this.raw.levels;
  }

  set levels(value: number | undefined) {
    this.raw.levels = value;
  }
}
