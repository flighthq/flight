import type {
  ColorLut as ColorLutRaw,
  LookupTableGradeAdjustment as LookupTableGradeAdjustmentRaw,
} from '@flighthq/adjustments/contract';
import { createLookupTableGradeAdjustment } from '@flighthq/adjustments/contract';

import { ColorLut } from './colorLut.ts';
import { ColorLutAdjustment } from './colorLutAdjustment.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class LookupTableGradeAdjustment extends ColorLutAdjustment {
  declare readonly raw: LookupTableGradeAdjustmentRaw;

  constructor(raw: LookupTableGradeAdjustmentRaw = createLookupTableGradeAdjustment()) {
    super(raw);
  }

  static override from(raw: LookupTableGradeAdjustmentRaw): LookupTableGradeAdjustment {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof LookupTableGradeAdjustment
        ? (new Class(raw) as LookupTableGradeAdjustment)
        : new LookupTableGradeAdjustment(raw);
    }
    if (wrapper instanceof LookupTableGradeAdjustment) return wrapper;
    throw new TypeError('Cannot create LookupTableGradeAdjustment: the entity already has a different wrapper');
  }

  override get kind(): 'LookupTableGradeAdjustment' {
    return this.raw.kind;
  }

  override set kind(value: 'LookupTableGradeAdjustment') {
    this.raw.kind = value;
  }

  get lut(): ColorLut | undefined {
    const raw = this.raw.lut;
    return raw === null || raw === undefined ? raw : ColorLut.from(raw);
  }

  set lut(value: ColorLut | ColorLutRaw | undefined) {
    this.raw.lut = value instanceof Entity ? value.raw : value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }
}
