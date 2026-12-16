import type { AdvancedBlendMode, BlendEffect as BlendEffectRaw } from '@flighthq/effects/contract';
import { createBlendEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BlendEffect extends Effect {
  declare readonly raw: BlendEffectRaw;

  constructor(raw: BlendEffectRaw) {
    super(raw);
  }

  static create(
    mode: AdvancedBlendMode,
    options?: Readonly<Omit<EntityWithoutRuntime<BlendEffectRaw>, 'kind' | 'mode'>>,
  ): BlendEffect {
    return new BlendEffect(createBlendEffect(mode, options));
  }

  static override from(raw: BlendEffectRaw): BlendEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BlendEffect
        ? (new Class(raw) as BlendEffect)
        : new BlendEffect(raw);
    }
    if (wrapper instanceof BlendEffect) return wrapper;
    throw new TypeError('Cannot create BlendEffect: the entity already has a different wrapper');
  }

  get backdropKey(): string | undefined {
    return this.raw.backdropKey;
  }

  set backdropKey(value: string | undefined) {
    this.raw.backdropKey = value;
  }

  override get kind(): 'BlendEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BlendEffect') {
    this.raw.kind = value;
  }

  get mode(): AdvancedBlendMode {
    return this.raw.mode;
  }

  set mode(value: AdvancedBlendMode) {
    this.raw.mode = value;
  }

  get opacity(): number | undefined {
    return this.raw.opacity;
  }

  set opacity(value: number | undefined) {
    this.raw.opacity = value;
  }
}
