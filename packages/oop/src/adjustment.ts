import type { Adjustment as AdjustmentRaw, AdjustmentKind } from '@flighthq/adjustments/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class Adjustment extends Entity {
  declare readonly raw: AdjustmentRaw;

  constructor(raw: AdjustmentRaw) {
    super(raw);
  }

  static override from(raw: AdjustmentRaw): Adjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Adjustment
        ? (new Class(raw) as Adjustment)
        : new Adjustment(raw);
    }
    if (wrapper instanceof Adjustment) return wrapper;
    throw new TypeError('Cannot create Adjustment: the entity already has a different wrapper');
  }

  get kind(): AdjustmentKind {
    return this.raw.kind;
  }

  set kind(value: AdjustmentKind) {
    this.raw.kind = value;
  }
}
