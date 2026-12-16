import type { FilmGrainEffect as FilmGrainEffectRaw } from '@flighthq/effects/contract';
import { createFilmGrainEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class FilmGrainEffect extends Effect {
  declare readonly raw: FilmGrainEffectRaw;

  constructor(raw: FilmGrainEffectRaw = createFilmGrainEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<FilmGrainEffectRaw>, 'kind'>>): FilmGrainEffect {
    return new FilmGrainEffect(createFilmGrainEffect(options));
  }

  static override from(raw: FilmGrainEffectRaw): FilmGrainEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FilmGrainEffect
        ? (new Class(raw) as FilmGrainEffect)
        : new FilmGrainEffect(raw);
    }
    if (wrapper instanceof FilmGrainEffect) return wrapper;
    throw new TypeError('Cannot create FilmGrainEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'FilmGrainEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'FilmGrainEffect') {
    this.raw.kind = value;
  }

  get seed(): number | undefined {
    return this.raw.seed;
  }

  set seed(value: number | undefined) {
    this.raw.seed = value;
  }

  get size(): number | undefined {
    return this.raw.size;
  }

  set size(value: number | undefined) {
    this.raw.size = value;
  }
}
