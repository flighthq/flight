import type { LiftGammaGainAdjustment as LiftGammaGainAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createLiftGammaGainAdjustment } from '@flighthq/adjustments/contract';

import { ColorLutAdjustment } from './colorLutAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class LiftGammaGainAdjustment extends ColorLutAdjustment {
  declare readonly raw: LiftGammaGainAdjustmentRaw;

  constructor(raw: LiftGammaGainAdjustmentRaw = createLiftGammaGainAdjustment()) {
    super(raw);
  }

  static override from(raw: LiftGammaGainAdjustmentRaw): LiftGammaGainAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LiftGammaGainAdjustment
        ? (new Class(raw) as LiftGammaGainAdjustment)
        : new LiftGammaGainAdjustment(raw);
    }
    if (wrapper instanceof LiftGammaGainAdjustment) return wrapper;
    throw new TypeError('Cannot create LiftGammaGainAdjustment: the entity already has a different wrapper');
  }

  get gain(): number | undefined {
    return this.raw.gain;
  }

  set gain(value: number | undefined) {
    this.raw.gain = value;
  }

  get gamma(): number | undefined {
    return this.raw.gamma;
  }

  set gamma(value: number | undefined) {
    this.raw.gamma = value;
  }

  override get kind(): 'LiftGammaGainAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'LiftGammaGainAdjustment') {
    this.raw.kind = value;
  }

  get lift(): number | undefined {
    return this.raw.lift;
  }

  set lift(value: number | undefined) {
    this.raw.lift = value;
  }
}
