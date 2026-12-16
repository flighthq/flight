import type { CrtEffect as CrtEffectRaw } from '@flighthq/effects/contract';
import { createCrtEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class CrtEffect extends Effect {
  declare readonly raw: CrtEffectRaw;

  constructor(raw: CrtEffectRaw = createCrtEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<CrtEffectRaw>, 'kind'>>): CrtEffect {
    return new CrtEffect(createCrtEffect(options));
  }

  static override from(raw: CrtEffectRaw): CrtEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof CrtEffect
        ? (new Class(raw) as CrtEffect)
        : new CrtEffect(raw);
    }
    if (wrapper instanceof CrtEffect) return wrapper;
    throw new TypeError('Cannot create CrtEffect: the entity already has a different wrapper');
  }

  get aberration(): number | undefined {
    return this.raw.aberration;
  }

  set aberration(value: number | undefined) {
    this.raw.aberration = value;
  }

  get curvature(): number | undefined {
    return this.raw.curvature;
  }

  set curvature(value: number | undefined) {
    this.raw.curvature = value;
  }

  override get kind(): 'CrtEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'CrtEffect') {
    this.raw.kind = value;
  }

  get scanlineIntensity(): number | undefined {
    return this.raw.scanlineIntensity;
  }

  set scanlineIntensity(value: number | undefined) {
    this.raw.scanlineIntensity = value;
  }

  get vignette(): number | undefined {
    return this.raw.vignette;
  }

  set vignette(value: number | undefined) {
    this.raw.vignette = value;
  }
}
