import type { BlurEffect as BlurEffectRaw } from '@flighthq/effects/contract';
import { createBlurEffect, getBlurEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BlurEffect extends Effect {
  declare readonly raw: BlurEffectRaw;

  constructor(raw: BlurEffectRaw = createBlurEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<BlurEffectRaw>, 'kind'>>): BlurEffect {
    return new BlurEffect(createBlurEffect(options));
  }

  static override from(raw: BlurEffectRaw): BlurEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BlurEffect
        ? (new Class(raw) as BlurEffect)
        : new BlurEffect(raw);
    }
    if (wrapper instanceof BlurEffect) return wrapper;
    throw new TypeError('Cannot create BlurEffect: the entity already has a different wrapper');
  }

  get blurX(): number | undefined {
    return this.raw.blurX;
  }

  set blurX(value: number | undefined) {
    this.raw.blurX = value;
  }

  get blurY(): number | undefined {
    return this.raw.blurY;
  }

  set blurY(value: number | undefined) {
    this.raw.blurY = value;
  }

  override get kind(): 'BlurEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BlurEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getBlurEffectPadding(this.raw);
  }
}
