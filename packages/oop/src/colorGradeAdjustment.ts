import type { ColorGradeAdjustment as ColorGradeAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createColorGradeAdjustment } from '@flighthq/adjustments/contract';

import { ColorLutAdjustment } from './colorLutAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ColorGradeAdjustment extends ColorLutAdjustment {
  declare readonly raw: ColorGradeAdjustmentRaw;

  constructor(raw: ColorGradeAdjustmentRaw = createColorGradeAdjustment()) {
    super(raw);
  }

  static override from(raw: ColorGradeAdjustmentRaw): ColorGradeAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ColorGradeAdjustment
        ? (new Class(raw) as ColorGradeAdjustment)
        : new ColorGradeAdjustment(raw);
    }
    if (wrapper instanceof ColorGradeAdjustment) return wrapper;
    throw new TypeError('Cannot create ColorGradeAdjustment: the entity already has a different wrapper');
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

  get exposure(): number | undefined {
    return this.raw.exposure;
  }

  set exposure(value: number | undefined) {
    this.raw.exposure = value;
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

  override get kind(): 'ColorGradeAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'ColorGradeAdjustment') {
    this.raw.kind = value;
  }

  get lift(): number | undefined {
    return this.raw.lift;
  }

  set lift(value: number | undefined) {
    this.raw.lift = value;
  }

  get saturation(): number | undefined {
    return this.raw.saturation;
  }

  set saturation(value: number | undefined) {
    this.raw.saturation = value;
  }

  get temperature(): number | undefined {
    return this.raw.temperature;
  }

  set temperature(value: number | undefined) {
    this.raw.temperature = value;
  }

  get tint(): number | undefined {
    return this.raw.tint;
  }

  set tint(value: number | undefined) {
    this.raw.tint = value;
  }
}
