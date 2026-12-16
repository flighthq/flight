import type {
  ColorBlindSimulationAdjustment as ColorBlindSimulationAdjustmentRaw,
  ColorBlindType,
} from '@flighthq/adjustments/contract';
import { createColorBlindSimulationAdjustment } from '@flighthq/adjustments/contract';

import { ColorMatrixAdjustment } from './colorMatrixAdjustment.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class ColorBlindSimulationAdjustment extends ColorMatrixAdjustment {
  declare readonly raw: ColorBlindSimulationAdjustmentRaw;

  constructor(raw: ColorBlindSimulationAdjustmentRaw = createColorBlindSimulationAdjustment()) {
    super(raw);
  }

  static override from(raw: ColorBlindSimulationAdjustmentRaw): ColorBlindSimulationAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof ColorBlindSimulationAdjustment
        ? (new Class(raw) as ColorBlindSimulationAdjustment)
        : new ColorBlindSimulationAdjustment(raw);
    }
    if (wrapper instanceof ColorBlindSimulationAdjustment) return wrapper;
    throw new TypeError('Cannot create ColorBlindSimulationAdjustment: the entity already has a different wrapper');
  }

  override get kind(): 'ColorBlindSimulationAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'ColorBlindSimulationAdjustment') {
    this.raw.kind = value;
  }

  get type(): ColorBlindType | undefined {
    return this.raw.type;
  }

  set type(value: ColorBlindType | undefined) {
    this.raw.type = value;
  }
}
