import type { FilmEmulationEffect as FilmEmulationEffectRaw } from '@flighthq/effects/contract';
import { createFilmEmulationEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class FilmEmulationEffect extends Effect {
  declare readonly raw: FilmEmulationEffectRaw;

  constructor(raw: FilmEmulationEffectRaw = createFilmEmulationEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<FilmEmulationEffectRaw>, 'kind'>>): FilmEmulationEffect {
    return new FilmEmulationEffect(createFilmEmulationEffect(options));
  }

  static override from(raw: FilmEmulationEffectRaw): FilmEmulationEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof FilmEmulationEffect
        ? (new Class(raw) as FilmEmulationEffect)
        : new FilmEmulationEffect(raw);
    }
    if (wrapper instanceof FilmEmulationEffect) return wrapper;
    throw new TypeError('Cannot create FilmEmulationEffect: the entity already has a different wrapper');
  }

  get gateWeave(): number | undefined {
    return this.raw.gateWeave;
  }

  set gateWeave(value: number | undefined) {
    this.raw.gateWeave = value;
  }

  get grainIntensity(): number | undefined {
    return this.raw.grainIntensity;
  }

  set grainIntensity(value: number | undefined) {
    this.raw.grainIntensity = value;
  }

  get halationRadius(): number | undefined {
    return this.raw.halationRadius;
  }

  set halationRadius(value: number | undefined) {
    this.raw.halationRadius = value;
  }

  get halationStrength(): number | undefined {
    return this.raw.halationStrength;
  }

  set halationStrength(value: number | undefined) {
    this.raw.halationStrength = value;
  }

  override get kind(): 'FilmEmulationEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'FilmEmulationEffect') {
    this.raw.kind = value;
  }
}
