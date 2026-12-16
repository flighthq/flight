import type { BevelEffect as BevelEffectRaw, EffectSourceMode } from '@flighthq/effects/contract';
import { createBevelEffect, getBevelEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BevelEffect extends Effect {
  declare readonly raw: BevelEffectRaw;

  constructor(raw: BevelEffectRaw = createBevelEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<BevelEffectRaw>, 'kind'>>): BevelEffect {
    return new BevelEffect(createBevelEffect(options));
  }

  static override from(raw: BevelEffectRaw): BevelEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BevelEffect
        ? (new Class(raw) as BevelEffect)
        : new BevelEffect(raw);
    }
    if (wrapper instanceof BevelEffect) return wrapper;
    throw new TypeError('Cannot create BevelEffect: the entity already has a different wrapper');
  }

  get angle(): number | undefined {
    return this.raw.angle;
  }

  set angle(value: number | undefined) {
    this.raw.angle = value;
  }

  get bevelType(): 'full' | 'inner' | 'outer' | undefined {
    return this.raw.bevelType;
  }

  set bevelType(value: 'full' | 'inner' | 'outer' | undefined) {
    this.raw.bevelType = value;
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

  get distance(): number | undefined {
    return this.raw.distance;
  }

  set distance(value: number | undefined) {
    this.raw.distance = value;
  }

  get highlightAlpha(): number | undefined {
    return this.raw.highlightAlpha;
  }

  set highlightAlpha(value: number | undefined) {
    this.raw.highlightAlpha = value;
  }

  get highlightColor(): number | undefined {
    return this.raw.highlightColor;
  }

  set highlightColor(value: number | undefined) {
    this.raw.highlightColor = value;
  }

  override get kind(): 'BevelEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'BevelEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getBevelEffectPadding(this.raw);
  }

  get quality(): number | undefined {
    return this.raw.quality;
  }

  set quality(value: number | undefined) {
    this.raw.quality = value;
  }

  get shadowAlpha(): number | undefined {
    return this.raw.shadowAlpha;
  }

  set shadowAlpha(value: number | undefined) {
    this.raw.shadowAlpha = value;
  }

  get shadowColor(): number | undefined {
    return this.raw.shadowColor;
  }

  set shadowColor(value: number | undefined) {
    this.raw.shadowColor = value;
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
