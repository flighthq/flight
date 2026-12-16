import type { LensFlareEffect as LensFlareEffectRaw } from '@flighthq/effects/contract';
import { createLensFlareEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class LensFlareEffect extends Effect {
  declare readonly raw: LensFlareEffectRaw;

  constructor(raw: LensFlareEffectRaw = createLensFlareEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<LensFlareEffectRaw>, 'kind'>>): LensFlareEffect {
    return new LensFlareEffect(createLensFlareEffect(options));
  }

  static override from(raw: LensFlareEffectRaw): LensFlareEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LensFlareEffect
        ? (new Class(raw) as LensFlareEffect)
        : new LensFlareEffect(raw);
    }
    if (wrapper instanceof LensFlareEffect) return wrapper;
    throw new TypeError('Cannot create LensFlareEffect: the entity already has a different wrapper');
  }

  get ghosts(): number | undefined {
    return this.raw.ghosts;
  }

  set ghosts(value: number | undefined) {
    this.raw.ghosts = value;
  }

  get halo(): number | undefined {
    return this.raw.halo;
  }

  set halo(value: number | undefined) {
    this.raw.halo = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'LensFlareEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'LensFlareEffect') {
    this.raw.kind = value;
  }

  get threshold(): number | undefined {
    return this.raw.threshold;
  }

  set threshold(value: number | undefined) {
    this.raw.threshold = value;
  }
}
