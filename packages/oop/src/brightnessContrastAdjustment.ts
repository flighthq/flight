import type { BrightnessContrastAdjustment as BrightnessContrastAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createBrightnessContrastAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class BrightnessContrastAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: BrightnessContrastAdjustmentRaw;

  constructor(raw: BrightnessContrastAdjustmentRaw = createBrightnessContrastAdjustment()) {
    super(raw);
  }

  static override from(raw: BrightnessContrastAdjustmentRaw): BrightnessContrastAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BrightnessContrastAdjustment
        ? (new Class(raw) as BrightnessContrastAdjustment)
        : new BrightnessContrastAdjustment(raw);
    }
    if (wrapper instanceof BrightnessContrastAdjustment) return wrapper;
    throw new TypeError('Cannot create BrightnessContrastAdjustment: the entity already has a different wrapper');
  }

  get brightness(): number | undefined {
    return this.raw.brightness;
  }

  set brightness(value: number | undefined) {
    this.raw.brightness = value;
  }

  get contrast(): number | undefined {
    return this.raw.contrast;
  }

  set contrast(value: number | undefined) {
    this.raw.contrast = value;
  }

  override get kind(): 'BrightnessContrastAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'BrightnessContrastAdjustment') {
    this.raw.kind = value;
  }
}
