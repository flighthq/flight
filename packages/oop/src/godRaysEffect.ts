import type { GodRaysEffect as GodRaysEffectRaw } from '@flighthq/effects/contract';
import {
  computeGodRaysAccumulationScale,
  computeGodRaysLightCenter,
  computeGodRaysSampleWeight,
  computeGodRaysStepSize,
  createGodRaysEffect,
} from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class GodRaysEffect extends Effect {
  declare readonly raw: GodRaysEffectRaw;

  constructor(raw: GodRaysEffectRaw = createGodRaysEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<GodRaysEffectRaw>, 'kind'>>): GodRaysEffect {
    return new GodRaysEffect(createGodRaysEffect(options));
  }

  static override from(raw: GodRaysEffectRaw): GodRaysEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof GodRaysEffect
        ? (new Class(raw) as GodRaysEffect)
        : new GodRaysEffect(raw);
    }
    if (wrapper instanceof GodRaysEffect) return wrapper;
    throw new TypeError('Cannot create GodRaysEffect: the entity already has a different wrapper');
  }

  get centerX(): number | undefined {
    return this.raw.centerX;
  }

  set centerX(value: number | undefined) {
    this.raw.centerX = value;
  }

  get centerY(): number | undefined {
    return this.raw.centerY;
  }

  set centerY(value: number | undefined) {
    this.raw.centerY = value;
  }

  get decay(): number | undefined {
    return this.raw.decay;
  }

  set decay(value: number | undefined) {
    this.raw.decay = value;
  }

  get density(): number | undefined {
    return this.raw.density;
  }

  set density(value: number | undefined) {
    this.raw.density = value;
  }

  get exposure(): number | undefined {
    return this.raw.exposure;
  }

  set exposure(value: number | undefined) {
    this.raw.exposure = value;
  }

  override get kind(): 'GodRaysEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'GodRaysEffect') {
    this.raw.kind = value;
  }

  get samples(): number | undefined {
    return this.raw.samples;
  }

  set samples(value: number | undefined) {
    this.raw.samples = value;
  }

  get weight(): number | undefined {
    return this.raw.weight;
  }

  set weight(value: number | undefined) {
    this.raw.weight = value;
  }

  computeAccumulationScale(): number {
    return computeGodRaysAccumulationScale(this.raw);
  }

  computeLightCenter(out: [number, number]): void {
    computeGodRaysLightCenter(this.raw, out);
  }

  computeSampleWeight(sampleIndex: number): number {
    return computeGodRaysSampleWeight(this.raw, sampleIndex);
  }

  computeStepSize(px: number, py: number, out: [number, number]): void {
    computeGodRaysStepSize(this.raw, px, py, out);
  }
}
