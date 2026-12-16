import type { ScreenSpaceFogEffect as ScreenSpaceFogEffectRaw } from '@flighthq/effects/contract';
import { createScreenSpaceFogEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ScreenSpaceFogEffect extends Effect {
  declare readonly raw: ScreenSpaceFogEffectRaw;

  constructor(raw: ScreenSpaceFogEffectRaw = createScreenSpaceFogEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<ScreenSpaceFogEffectRaw>, 'kind'>>): ScreenSpaceFogEffect {
    return new ScreenSpaceFogEffect(createScreenSpaceFogEffect(options));
  }

  static override from(raw: ScreenSpaceFogEffectRaw): ScreenSpaceFogEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ScreenSpaceFogEffect
        ? (new Class(raw) as ScreenSpaceFogEffect)
        : new ScreenSpaceFogEffect(raw);
    }
    if (wrapper instanceof ScreenSpaceFogEffect) return wrapper;
    throw new TypeError('Cannot create ScreenSpaceFogEffect: the entity already has a different wrapper');
  }

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  get density(): number | undefined {
    return this.raw.density;
  }

  set density(value: number | undefined) {
    this.raw.density = value;
  }

  get far(): number | undefined {
    return this.raw.far;
  }

  set far(value: number | undefined) {
    this.raw.far = value;
  }

  override get kind(): 'ScreenSpaceFogEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ScreenSpaceFogEffect') {
    this.raw.kind = value;
  }

  get near(): number | undefined {
    return this.raw.near;
  }

  set near(value: number | undefined) {
    this.raw.near = value;
  }
}
