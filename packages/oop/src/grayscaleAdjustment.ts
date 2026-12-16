import type { GrayscaleAdjustment as GrayscaleAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createGrayscaleAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class GrayscaleAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: GrayscaleAdjustmentRaw;

  constructor(raw: GrayscaleAdjustmentRaw = createGrayscaleAdjustment()) {
    super(raw);
  }

  static override from(raw: GrayscaleAdjustmentRaw): GrayscaleAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof GrayscaleAdjustment
        ? (new Class(raw) as GrayscaleAdjustment)
        : new GrayscaleAdjustment(raw);
    }
    if (wrapper instanceof GrayscaleAdjustment) return wrapper;
    throw new TypeError('Cannot create GrayscaleAdjustment: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'GrayscaleAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'GrayscaleAdjustment') {
    this.raw.kind = value;
  }
}
