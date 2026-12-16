import type { EffectSourceMode, GradientBevelEffect as GradientBevelEffectRaw } from '@flighthq/effects/contract';
import { createGradientBevelEffect, getGradientBevelEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class GradientBevelEffect extends Effect {
  declare readonly raw: GradientBevelEffectRaw;

  constructor(raw: GradientBevelEffectRaw) {
    super(raw);
  }

  static create(options: Readonly<Omit<EntityWithoutRuntime<GradientBevelEffectRaw>, 'kind'>>): GradientBevelEffect {
    return new GradientBevelEffect(createGradientBevelEffect(options));
  }

  static override from(raw: GradientBevelEffectRaw): GradientBevelEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof GradientBevelEffect
        ? (new Class(raw) as GradientBevelEffect)
        : new GradientBevelEffect(raw);
    }
    if (wrapper instanceof GradientBevelEffect) return wrapper;
    throw new TypeError('Cannot create GradientBevelEffect: the entity already has a different wrapper');
  }

  get alphas(): ReadonlyArray<number> {
    return this.raw.alphas;
  }

  set alphas(value: ReadonlyArray<number>) {
    this.raw.alphas = value;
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

  get colors(): ReadonlyArray<number> {
    return this.raw.colors;
  }

  set colors(value: ReadonlyArray<number>) {
    this.raw.colors = value;
  }

  get distance(): number | undefined {
    return this.raw.distance;
  }

  set distance(value: number | undefined) {
    this.raw.distance = value;
  }

  override get kind(): 'GradientBevelEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'GradientBevelEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getGradientBevelEffectPadding(this.raw);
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
