import type {
  ColorScaleBiasAdjustment as ColorScaleBiasAdjustmentRaw,
  ColorScaleBiasLike,
} from '@flighthq/adjustments/contract';
import { createColorScaleBiasAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ColorScaleBiasAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: ColorScaleBiasAdjustmentRaw;

  constructor(raw: ColorScaleBiasAdjustmentRaw) {
    super(raw);
  }

  static createColorScaleBiasAdjustment(colorScaleBias: Readonly<ColorScaleBiasLike>): ColorScaleBiasAdjustment {
    return new ColorScaleBiasAdjustment(createColorScaleBiasAdjustment(colorScaleBias));
  }

  static override from(raw: ColorScaleBiasAdjustmentRaw): ColorScaleBiasAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ColorScaleBiasAdjustment
        ? (new Class(raw) as ColorScaleBiasAdjustment)
        : new ColorScaleBiasAdjustment(raw);
    }
    if (wrapper instanceof ColorScaleBiasAdjustment) return wrapper;
    throw new TypeError('Cannot create ColorScaleBiasAdjustment: the entity already has a different wrapper');
  }

  get colorScaleBias(): Readonly<ColorScaleBiasLike> {
    return this.raw.colorScaleBias;
  }

  set colorScaleBias(value: Readonly<ColorScaleBiasLike>) {
    this.raw.colorScaleBias = value;
  }

  override get kind(): 'ColorScaleBiasAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'ColorScaleBiasAdjustment') {
    this.raw.kind = value;
  }
}
