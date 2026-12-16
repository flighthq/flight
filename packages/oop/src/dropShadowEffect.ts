import type { DropShadowEffect as DropShadowEffectRaw, EffectSourceMode } from '@flighthq/effects/contract';
import { createDropShadowEffect, getDropShadowEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class DropShadowEffect extends Effect {
  declare readonly raw: DropShadowEffectRaw;

  constructor(raw: DropShadowEffectRaw = createDropShadowEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<DropShadowEffectRaw>, 'kind'>>): DropShadowEffect {
    return new DropShadowEffect(createDropShadowEffect(options));
  }

  static override from(raw: DropShadowEffectRaw): DropShadowEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof DropShadowEffect
        ? (new Class(raw) as DropShadowEffect)
        : new DropShadowEffect(raw);
    }
    if (wrapper instanceof DropShadowEffect) return wrapper;
    throw new TypeError('Cannot create DropShadowEffect: the entity already has a different wrapper');
  }

  get alpha(): number | undefined {
    return this.raw.alpha;
  }

  set alpha(value: number | undefined) {
    this.raw.alpha = value;
  }

  get angle(): number | undefined {
    return this.raw.angle;
  }

  set angle(value: number | undefined) {
    this.raw.angle = value;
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

  get distance(): number | undefined {
    return this.raw.distance;
  }

  set distance(value: number | undefined) {
    this.raw.distance = value;
  }

  override get kind(): 'DropShadowEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'DropShadowEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getDropShadowEffectPadding(this.raw);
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
