import type { PackResult as PackResultRaw, PackedRectangle, RectangleId } from '@flighthq/binpack/contract';
import { getPackResultOccupancy } from '@flighthq/binpack/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class PackResult extends Entity {
  declare readonly raw: PackResultRaw;

  constructor(raw: PackResultRaw) {
    super(raw);
  }

  static override from(raw: PackResultRaw): PackResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new PackResult(raw);
    if (wrapper instanceof PackResult) return wrapper;
    throw new TypeError('Cannot create PackResult: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  /**
   * Fraction of the reported bin actually covered by placements, in [0, 1]. Placed area over
   * `width * height`; 0 for an empty or zero-extent result rather than NaN, since "nothing packed"
   * is an expected outcome and not a division error the caller should have to guard.
   *
   * Measures the REPORTED extent, so power-of-two or square rounding shows up as the padding waste
   * it is -- which is usually the number a caller comparing packings wants to see.
   */
  get occupancy(): number {
    return getPackResultOccupancy(this.raw);
  }

  get placements(): PackedRectangle[] {
    return this.raw.placements;
  }

  set placements(value: PackedRectangle[]) {
    this.raw.placements = value;
  }

  get unpacked(): RectangleId[] {
    return this.raw.unpacked;
  }

  set unpacked(value: RectangleId[]) {
    this.raw.unpacked = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }
}
