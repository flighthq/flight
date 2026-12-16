import type { ColorMatrixAdjustment as ColorMatrixAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createColorMatrixAdjustment } from '@flighthq/adjustments/contract';

import { Adjustment } from './adjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ColorMatrixAdjustment extends Adjustment {
  declare readonly raw: ColorMatrixAdjustmentRaw;

  constructor(raw: ColorMatrixAdjustmentRaw) {
    super(raw);
  }

  static create(colorMatrix: Readonly<Float32Array>): ColorMatrixAdjustment {
    return new ColorMatrixAdjustment(createColorMatrixAdjustment(colorMatrix));
  }

  static override from(raw: ColorMatrixAdjustmentRaw): ColorMatrixAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ColorMatrixAdjustment
        ? (new Class(raw) as ColorMatrixAdjustment)
        : new ColorMatrixAdjustment(raw);
    }
    if (wrapper instanceof ColorMatrixAdjustment) return wrapper;
    throw new TypeError('Cannot create ColorMatrixAdjustment: the entity already has a different wrapper');
  }

  get colorMatrix(): Readonly<Float32Array> {
    return this.raw.colorMatrix;
  }

  set colorMatrix(value: Readonly<Float32Array>) {
    this.raw.colorMatrix = value;
  }
}
