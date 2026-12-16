import type { InnerEffectSourceMode, InnerGlowEffect as InnerGlowEffectRaw } from '@flighthq/effects/contract';
import { createInnerGlowEffect, getInnerGlowEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class InnerGlowEffect extends Effect {
  declare readonly raw: InnerGlowEffectRaw;

  constructor(raw: InnerGlowEffectRaw = createInnerGlowEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<InnerGlowEffectRaw>, 'kind'>>): InnerGlowEffect {
    return new InnerGlowEffect(createInnerGlowEffect(options));
  }

  static override from(raw: InnerGlowEffectRaw): InnerGlowEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof InnerGlowEffect
        ? (new Class(raw) as InnerGlowEffect)
        : new InnerGlowEffect(raw);
    }
    if (wrapper instanceof InnerGlowEffect) return wrapper;
    throw new TypeError('Cannot create InnerGlowEffect: the entity already has a different wrapper');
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

  override get kind(): 'InnerGlowEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'InnerGlowEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getInnerGlowEffectPadding(this.raw);
  }

  get quality(): number | undefined {
    return this.raw.quality;
  }

  set quality(value: number | undefined) {
    this.raw.quality = value;
  }

  get sourceMode(): InnerEffectSourceMode | undefined {
    return this.raw.sourceMode;
  }

  set sourceMode(value: InnerEffectSourceMode | undefined) {
    this.raw.sourceMode = value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }
}
