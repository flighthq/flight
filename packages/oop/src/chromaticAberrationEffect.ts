import type { ChromaticAberrationEffect as ChromaticAberrationEffectRaw } from '@flighthq/effects/contract';
import { createChromaticAberrationEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ChromaticAberrationEffect extends Effect {
  declare readonly raw: ChromaticAberrationEffectRaw;

  constructor(raw: ChromaticAberrationEffectRaw = createChromaticAberrationEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<ChromaticAberrationEffectRaw>, 'kind'>>,
  ): ChromaticAberrationEffect {
    return new ChromaticAberrationEffect(createChromaticAberrationEffect(options));
  }

  static override from(raw: ChromaticAberrationEffectRaw): ChromaticAberrationEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ChromaticAberrationEffect
        ? (new Class(raw) as ChromaticAberrationEffect)
        : new ChromaticAberrationEffect(raw);
    }
    if (wrapper instanceof ChromaticAberrationEffect) return wrapper;
    throw new TypeError('Cannot create ChromaticAberrationEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'ChromaticAberrationEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ChromaticAberrationEffect') {
    this.raw.kind = value;
  }

  get radial(): boolean | undefined {
    return this.raw.radial;
  }

  set radial(value: boolean | undefined) {
    this.raw.radial = value;
  }
}
