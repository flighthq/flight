import type { InvertAdjustment as InvertAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createInvertAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class InvertAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: InvertAdjustmentRaw;

  constructor(raw: InvertAdjustmentRaw = createInvertAdjustment()) {
    super(raw);
  }

  static override from(raw: InvertAdjustmentRaw): InvertAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof InvertAdjustment
        ? (new Class(raw) as InvertAdjustment)
        : new InvertAdjustment(raw);
    }
    if (wrapper instanceof InvertAdjustment) return wrapper;
    throw new TypeError('Cannot create InvertAdjustment: the entity already has a different wrapper');
  }

  get intensity(): number | undefined {
    return this.raw.intensity;
  }

  set intensity(value: number | undefined) {
    this.raw.intensity = value;
  }

  override get kind(): 'InvertAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'InvertAdjustment') {
    this.raw.kind = value;
  }
}
