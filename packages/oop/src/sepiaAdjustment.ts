import type { SepiaAdjustment as SepiaAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createSepiaAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SepiaAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: SepiaAdjustmentRaw;

  constructor(raw: SepiaAdjustmentRaw = createSepiaAdjustment()) {
    super(raw);
  }

  static override from(raw: SepiaAdjustmentRaw): SepiaAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SepiaAdjustment
        ? (new Class(raw) as SepiaAdjustment)
        : new SepiaAdjustment(raw);
    }
    if (wrapper instanceof SepiaAdjustment) return wrapper;
    throw new TypeError('Cannot create SepiaAdjustment: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'SepiaAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'SepiaAdjustment') {
    this.raw.kind = value;
  }
}
