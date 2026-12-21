import type { TintAdjustment as TintAdjustmentRaw } from '@flighthq/adjustments/contract';
import { createTintAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class TintAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: TintAdjustmentRaw;

  constructor(raw: TintAdjustmentRaw) {
    super(raw);
  }

  /**
   * Creates a multiply tint by `rgba`, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`): each channel is
   * scaled by that byte / 255, so 0xffffffff leaves content unchanged.
   */
  static createTintAdjustment(rgba: number): TintAdjustment {
    return new TintAdjustment(createTintAdjustment(rgba));
  }

  static override from(raw: TintAdjustmentRaw): TintAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TintAdjustment
        ? (new Class(raw) as TintAdjustment)
        : new TintAdjustment(raw);
    }
    if (wrapper instanceof TintAdjustment) return wrapper;
    throw new TypeError('Cannot create TintAdjustment: the entity already has a different wrapper');
  }

  override get kind(): 'TintAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'TintAdjustment') {
    this.raw.kind = value;
  }
}
