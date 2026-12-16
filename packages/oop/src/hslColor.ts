import type { HslColor as HslColorRaw } from '@flighthq/color/contract';
import { allocateHslColor } from '@flighthq/color/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class HslColor extends Entity {
  declare readonly raw: HslColorRaw;

  constructor(raw: HslColorRaw = allocateHslColor()) {
    super(raw);
  }

  /**
   * Allocates a fresh zeroed `HslColor` for use as an `rgbToHsl` out parameter.
   */
  static create(): HslColor {
    return new HslColor(allocateHslColor());
  }

  static override from(raw: HslColorRaw): HslColor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new HslColor(raw);
    if (wrapper instanceof HslColor) return wrapper;
    throw new TypeError('Cannot create HslColor: the entity already has a different wrapper');
  }

  get h(): number {
    return this.raw.h;
  }

  set h(value: number) {
    this.raw.h = value;
  }

  get l(): number {
    return this.raw.l;
  }

  set l(value: number) {
    this.raw.l = value;
  }

  get s(): number {
    return this.raw.s;
  }

  set s(value: number) {
    this.raw.s = value;
  }
}
