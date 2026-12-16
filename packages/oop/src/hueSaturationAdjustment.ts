import type { HueSaturationAdjustment as HueSaturationAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createHueSaturationAdjustment } from '@flighthq/adjustments/contract';

import { ColorLutAdjustment } from './colorLutAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class HueSaturationAdjustment extends ColorLutAdjustment {
  declare readonly raw: HueSaturationAdjustmentRaw;

  constructor(raw: HueSaturationAdjustmentRaw = createHueSaturationAdjustment()) {
    super(raw);
  }

  static override from(raw: HueSaturationAdjustmentRaw): HueSaturationAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof HueSaturationAdjustment
        ? (new Class(raw) as HueSaturationAdjustment)
        : new HueSaturationAdjustment(raw);
    }
    if (wrapper instanceof HueSaturationAdjustment) return wrapper;
    throw new TypeError('Cannot create HueSaturationAdjustment: the entity already has a different wrapper');
  }

  get hue(): number | undefined {
    return this.raw.hue;
  }

  set hue(value: number | undefined) {
    this.raw.hue = value;
  }

  override get kind(): 'HueSaturationAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'HueSaturationAdjustment') {
    this.raw.kind = value;
  }

  get lightness(): number | undefined {
    return this.raw.lightness;
  }

  set lightness(value: number | undefined) {
    this.raw.lightness = value;
  }

  get saturation(): number | undefined {
    return this.raw.saturation;
  }

  set saturation(value: number | undefined) {
    this.raw.saturation = value;
  }
}
