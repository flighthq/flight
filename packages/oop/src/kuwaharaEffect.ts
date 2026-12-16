import type { KuwaharaEffect as KuwaharaEffectRaw } from '@flighthq/effects/contract';
import {
  computeKuwaharaSectorPixelCount,
  computeKuwaharaSectorSize,
  createKuwaharaEffect,
} from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class KuwaharaEffect extends Effect {
  declare readonly raw: KuwaharaEffectRaw;

  constructor(raw: KuwaharaEffectRaw = createKuwaharaEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<KuwaharaEffectRaw>, 'kind'>>): KuwaharaEffect {
    return new KuwaharaEffect(createKuwaharaEffect(options));
  }

  static override from(raw: KuwaharaEffectRaw): KuwaharaEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof KuwaharaEffect
        ? (new Class(raw) as KuwaharaEffect)
        : new KuwaharaEffect(raw);
    }
    if (wrapper instanceof KuwaharaEffect) return wrapper;
    throw new TypeError('Cannot create KuwaharaEffect: the entity already has a different wrapper');
  }

  override get kind(): 'KuwaharaEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'KuwaharaEffect') {
    this.raw.kind = value;
  }

  get radius(): number | undefined {
    return this.raw.radius;
  }

  set radius(value: number | undefined) {
    this.raw.radius = value;
  }

  computeSectorPixelCount(): number {
    return computeKuwaharaSectorPixelCount(this.raw);
  }

  computeSectorSize(): number {
    return computeKuwaharaSectorSize(this.raw);
  }
}
