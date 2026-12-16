import type { EffectSourceMode, GradientGlowEffect as GradientGlowEffectRaw } from '@flighthq/effects/contract';
import { createGradientGlowEffect, getGradientGlowEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class GradientGlowEffect extends Effect {
  declare readonly raw: GradientGlowEffectRaw;

  constructor(raw: GradientGlowEffectRaw) {
    super(raw);
  }

  static create(options: Readonly<Omit<EntityWithoutRuntime<GradientGlowEffectRaw>, 'kind'>>): GradientGlowEffect {
    return new GradientGlowEffect(createGradientGlowEffect(options));
  }

  static override from(raw: GradientGlowEffectRaw): GradientGlowEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof GradientGlowEffect
        ? (new Class(raw) as GradientGlowEffect)
        : new GradientGlowEffect(raw);
    }
    if (wrapper instanceof GradientGlowEffect) return wrapper;
    throw new TypeError('Cannot create GradientGlowEffect: the entity already has a different wrapper');
  }

  get alphas(): ReadonlyArray<number> {
    return this.raw.alphas;
  }

  set alphas(value: ReadonlyArray<number>) {
    this.raw.alphas = value;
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

  get colors(): ReadonlyArray<number> {
    return this.raw.colors;
  }

  set colors(value: ReadonlyArray<number>) {
    this.raw.colors = value;
  }

  override get kind(): 'GradientGlowEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'GradientGlowEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getGradientGlowEffectPadding(this.raw);
  }

  get quality(): number | undefined {
    return this.raw.quality;
  }

  set quality(value: number | undefined) {
    this.raw.quality = value;
  }

  get ratios(): ReadonlyArray<number> {
    return this.raw.ratios;
  }

  set ratios(value: ReadonlyArray<number>) {
    this.raw.ratios = value;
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
