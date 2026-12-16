import type {
  ColorLutAdjustment as ColorLutAdjustmentRaw,
  ColorTransformFunction,
} from '@flighthq/adjustments/contract';

import { Adjustment } from './adjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ColorLutAdjustment extends Adjustment {
  declare readonly raw: ColorLutAdjustmentRaw;

  constructor(raw: ColorLutAdjustmentRaw) {
    super(raw);
  }

  static override from(raw: ColorLutAdjustmentRaw): ColorLutAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ColorLutAdjustment
        ? (new Class(raw) as ColorLutAdjustment)
        : new ColorLutAdjustment(raw);
    }
    if (wrapper instanceof ColorLutAdjustment) return wrapper;
    throw new TypeError('Cannot create ColorLutAdjustment: the entity already has a different wrapper');
  }

  get transform(): ColorTransformFunction {
    return this.raw.transform;
  }

  set transform(value: ColorTransformFunction) {
    this.raw.transform = value;
  }
}
