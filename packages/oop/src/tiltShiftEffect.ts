import type { TiltShiftEffect as TiltShiftEffectRaw } from '@flighthq/effects/contract';
import { createTiltShiftEffect, getTiltShiftEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class TiltShiftEffect extends Effect {
  declare readonly raw: TiltShiftEffectRaw;

  constructor(raw: TiltShiftEffectRaw = createTiltShiftEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<TiltShiftEffectRaw>, 'kind'>>): TiltShiftEffect {
    return new TiltShiftEffect(createTiltShiftEffect(options));
  }

  static override from(raw: TiltShiftEffectRaw): TiltShiftEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TiltShiftEffect
        ? (new Class(raw) as TiltShiftEffect)
        : new TiltShiftEffect(raw);
    }
    if (wrapper instanceof TiltShiftEffect) return wrapper;
    throw new TypeError('Cannot create TiltShiftEffect: the entity already has a different wrapper');
  }

  get blur(): number | undefined {
    return this.raw.blur;
  }

  set blur(value: number | undefined) {
    this.raw.blur = value;
  }

  get center(): number | undefined {
    return this.raw.center;
  }

  set center(value: number | undefined) {
    this.raw.center = value;
  }

  override get kind(): 'TiltShiftEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'TiltShiftEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getTiltShiftEffectPadding(this.raw);
  }

  get width(): number | undefined {
    return this.raw.width;
  }

  set width(value: number | undefined) {
    this.raw.width = value;
  }
}
