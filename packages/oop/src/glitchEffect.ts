import type { GlitchEffect as GlitchEffectRaw } from '@flighthq/effects/contract';
import { createGlitchEffect, getGlitchEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class GlitchEffect extends Effect {
  declare readonly raw: GlitchEffectRaw;

  constructor(raw: GlitchEffectRaw = createGlitchEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<GlitchEffectRaw>, 'kind'>>): GlitchEffect {
    return new GlitchEffect(createGlitchEffect(options));
  }

  static override from(raw: GlitchEffectRaw): GlitchEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof GlitchEffect
        ? (new Class(raw) as GlitchEffect)
        : new GlitchEffect(raw);
    }
    if (wrapper instanceof GlitchEffect) return wrapper;
    throw new TypeError('Cannot create GlitchEffect: the entity already has a different wrapper');
  }

  get blockSize(): number | undefined {
    return this.raw.blockSize;
  }

  set blockSize(value: number | undefined) {
    this.raw.blockSize = value;
  }

  get colorShift(): number | undefined {
    return this.raw.colorShift;
  }

  set colorShift(value: number | undefined) {
    this.raw.colorShift = value;
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'GlitchEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'GlitchEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getGlitchEffectPadding(this.raw);
  }

  get seed(): number | undefined {
    return this.raw.seed;
  }

  set seed(value: number | undefined) {
    this.raw.seed = value;
  }
}
