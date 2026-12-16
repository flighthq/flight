import type { HsvColor as HsvColorRaw } from '@flighthq/color/contract';
import { allocateHsvColor } from '@flighthq/color/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class HsvColor extends Entity {
  declare readonly raw: HsvColorRaw;

  constructor(raw: HsvColorRaw = allocateHsvColor()) {
    super(raw);
  }

  /**
   * Allocates a fresh zeroed `HsvColor` for use as an `rgbToHsv` out parameter.
   */
  static create(): HsvColor {
    return new HsvColor(allocateHsvColor());
  }

  static override from(raw: HsvColorRaw): HsvColor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new HsvColor(raw);
    if (wrapper instanceof HsvColor) return wrapper;
    throw new TypeError('Cannot create HsvColor: the entity already has a different wrapper');
  }

  get h(): number {
    return this.raw.h;
  }

  set h(value: number) {
    this.raw.h = value;
  }

  get s(): number {
    return this.raw.s;
  }

  set s(value: number) {
    this.raw.s = value;
  }

  get v(): number {
    return this.raw.v;
  }

  set v(value: number) {
    this.raw.v = value;
  }
}
