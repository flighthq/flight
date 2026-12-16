import type { PanniniProjectionEffect as PanniniProjectionEffectRaw } from '@flighthq/effects/contract';
import { createPanniniProjectionEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class PanniniProjectionEffect extends Effect {
  declare readonly raw: PanniniProjectionEffectRaw;

  constructor(raw: PanniniProjectionEffectRaw = createPanniniProjectionEffect()) {
    super(raw);
  }

  static create(
    options?: Readonly<Omit<EntityWithoutRuntime<PanniniProjectionEffectRaw>, 'kind'>>,
  ): PanniniProjectionEffect {
    return new PanniniProjectionEffect(createPanniniProjectionEffect(options));
  }

  static override from(raw: PanniniProjectionEffectRaw): PanniniProjectionEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof PanniniProjectionEffect
        ? (new Class(raw) as PanniniProjectionEffect)
        : new PanniniProjectionEffect(raw);
    }
    if (wrapper instanceof PanniniProjectionEffect) return wrapper;
    throw new TypeError('Cannot create PanniniProjectionEffect: the entity already has a different wrapper');
  }

  get compression(): number | undefined {
    return this.raw.compression;
  }

  set compression(value: number | undefined) {
    this.raw.compression = value;
  }

  get crop(): number | undefined {
    return this.raw.crop;
  }

  set crop(value: number | undefined) {
    this.raw.crop = value;
  }

  override get kind(): 'PanniniProjectionEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'PanniniProjectionEffect') {
    this.raw.kind = value;
  }
}
