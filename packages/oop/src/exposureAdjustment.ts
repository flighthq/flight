import type { ExposureAdjustment as ExposureAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createExposureAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ExposureAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: ExposureAdjustmentRaw;

  constructor(raw: ExposureAdjustmentRaw = createExposureAdjustment()) {
    super(raw);
  }

  static override from(raw: ExposureAdjustmentRaw): ExposureAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ExposureAdjustment
        ? (new Class(raw) as ExposureAdjustment)
        : new ExposureAdjustment(raw);
    }
    if (wrapper instanceof ExposureAdjustment) return wrapper;
    throw new TypeError('Cannot create ExposureAdjustment: the entity already has a different wrapper');
  }

  get exposure(): number | undefined {
    return this.raw.exposure;
  }

  set exposure(value: number | undefined) {
    this.raw.exposure = value;
  }

  override get kind(): 'ExposureAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'ExposureAdjustment') {
    this.raw.kind = value;
  }
}
