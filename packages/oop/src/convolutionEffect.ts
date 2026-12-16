import type { ConvolutionEffect as ConvolutionEffectRaw } from '@flighthq/effects/contract';
import { createConvolutionEffect, getConvolutionEffectPadding } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ConvolutionEffect extends Effect {
  declare readonly raw: ConvolutionEffectRaw;

  constructor(raw: ConvolutionEffectRaw) {
    super(raw);
  }

  static create(options: Readonly<Omit<EntityWithoutRuntime<ConvolutionEffectRaw>, 'kind'>>): ConvolutionEffect {
    return new ConvolutionEffect(createConvolutionEffect(options));
  }

  static override from(raw: ConvolutionEffectRaw): ConvolutionEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ConvolutionEffect
        ? (new Class(raw) as ConvolutionEffect)
        : new ConvolutionEffect(raw);
    }
    if (wrapper instanceof ConvolutionEffect) return wrapper;
    throw new TypeError('Cannot create ConvolutionEffect: the entity already has a different wrapper');
  }

  get bias(): number | undefined {
    return this.raw.bias;
  }

  set bias(value: number | undefined) {
    this.raw.bias = value;
  }

  get clamp(): boolean | undefined {
    return this.raw.clamp;
  }

  set clamp(value: boolean | undefined) {
    this.raw.clamp = value;
  }

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  get divisor(): number | undefined {
    return this.raw.divisor;
  }

  set divisor(value: number | undefined) {
    this.raw.divisor = value;
  }

  override get kind(): 'ConvolutionEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'ConvolutionEffect') {
    this.raw.kind = value;
  }

  get matrix(): ReadonlyArray<number> {
    return this.raw.matrix;
  }

  set matrix(value: ReadonlyArray<number>) {
    this.raw.matrix = value;
  }

  get matrixX(): number {
    return this.raw.matrixX;
  }

  set matrixX(value: number) {
    this.raw.matrixX = value;
  }

  get matrixY(): number {
    return this.raw.matrixY;
  }

  set matrixY(value: number) {
    this.raw.matrixY = value;
  }

  get padding(): EffectPadding {
    return getConvolutionEffectPadding(this.raw);
  }

  get preserveAlpha(): boolean | undefined {
    return this.raw.preserveAlpha;
  }

  set preserveAlpha(value: boolean | undefined) {
    this.raw.preserveAlpha = value;
  }
}
