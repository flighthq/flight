import type { BloomEffect as BloomEffectRaw } from '@flighthq/effects/contract';
import {
  computeBloomBlurRadius,
  computeBloomIntensity,
  computeBloomThreshold,
  createBloomEffect,
  getBloomEffectPadding,
} from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BloomEffect extends Effect {
  declare readonly raw: BloomEffectRaw;

  constructor(raw: BloomEffectRaw = createBloomEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<BloomEffectRaw>, 'kind'>>): BloomEffect {
    return new BloomEffect(createBloomEffect(options));
  }

  static override from(raw: BloomEffectRaw): BloomEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BloomEffect
        ? (new Class(raw) as BloomEffect)
        : new BloomEffect(raw);
    }
    if (wrapper instanceof BloomEffect) return wrapper;
    throw new TypeError('Cannot create BloomEffect: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'BloomEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BloomEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getBloomEffectPadding(this.raw);
  }

  get passes(): number | undefined {
    return this.raw.passes;
  }

  set passes(value: number | undefined) {
    this.raw.passes = value;
  }

  get radius(): number | undefined {
    return this.raw.radius;
  }

  set radius(value: number | undefined) {
    this.raw.radius = value;
  }

  get threshold(): number | undefined {
    return this.raw.threshold;
  }

  set threshold(value: number | undefined) {
    this.raw.threshold = value;
  }

  computeBlurRadius(): number {
    return computeBloomBlurRadius(this.raw);
  }

  computeIntensity(): number {
    return computeBloomIntensity(this.raw);
  }

  computeThreshold(): number {
    return computeBloomThreshold(this.raw);
  }
}
