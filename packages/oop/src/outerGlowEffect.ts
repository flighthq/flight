import type { EffectSourceMode, OuterGlowEffect as OuterGlowEffectRaw } from '@flighthq/effects/contract';
import { createOuterGlowEffect, getOuterGlowEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class OuterGlowEffect extends Effect {
  declare readonly raw: OuterGlowEffectRaw;

  constructor(raw: OuterGlowEffectRaw = createOuterGlowEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<OuterGlowEffectRaw>, 'kind'>>): OuterGlowEffect {
    return new OuterGlowEffect(createOuterGlowEffect(options));
  }

  static override from(raw: OuterGlowEffectRaw): OuterGlowEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof OuterGlowEffect
        ? (new Class(raw) as OuterGlowEffect)
        : new OuterGlowEffect(raw);
    }
    if (wrapper instanceof OuterGlowEffect) return wrapper;
    throw new TypeError('Cannot create OuterGlowEffect: the entity already has a different wrapper');
  }

  get alpha(): number | undefined {
    return this.raw.alpha;
  }

  set alpha(value: number | undefined) {
    this.raw.alpha = value;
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

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  override get kind(): 'OuterGlowEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'OuterGlowEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getOuterGlowEffectPadding(this.raw);
  }

  get quality(): number | undefined {
    return this.raw.quality;
  }

  set quality(value: number | undefined) {
    this.raw.quality = value;
  }

  get sourceMode(): EffectSourceMode | undefined {
    return this.raw.sourceMode;
  }

  set sourceMode(value: EffectSourceMode | undefined) {
    this.raw.sourceMode = value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }
}
