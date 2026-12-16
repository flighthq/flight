import type { ContactShadowsEffect as ContactShadowsEffectRaw } from '@flighthq/effects/contract';
import { createContactShadowsEffect, getContactShadowsEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ContactShadowsEffect extends Effect {
  declare readonly raw: ContactShadowsEffectRaw;

  constructor(raw: ContactShadowsEffectRaw = createContactShadowsEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<ContactShadowsEffectRaw>, 'kind'>>): ContactShadowsEffect {
    return new ContactShadowsEffect(createContactShadowsEffect(options));
  }

  static override from(raw: ContactShadowsEffectRaw): ContactShadowsEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ContactShadowsEffect
        ? (new Class(raw) as ContactShadowsEffect)
        : new ContactShadowsEffect(raw);
    }
    if (wrapper instanceof ContactShadowsEffect) return wrapper;
    throw new TypeError('Cannot create ContactShadowsEffect: the entity already has a different wrapper');
  }

  get distance(): number | undefined {
    return this.raw.distance;
  }

  set distance(value: number | undefined) {
    this.raw.distance = value;
  }

  override get kind(): 'ContactShadowsEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ContactShadowsEffect') {
    this.raw.kind = value;
  }

  get opacity(): number | undefined {
    return this.raw.opacity;
  }

  set opacity(value: number | undefined) {
    this.raw.opacity = value;
  }

  get padding(): EffectPadding {
    return getContactShadowsEffectPadding(this.raw);
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }

  get smoothness(): number | undefined {
    return this.raw.smoothness;
  }

  set smoothness(value: number | undefined) {
    this.raw.smoothness = value;
  }
}
