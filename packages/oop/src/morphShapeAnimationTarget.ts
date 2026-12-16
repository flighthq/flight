import type {
  MorphShape as MorphShapeRaw,
  MorphShapeAnimationTarget as MorphShapeAnimationTargetRaw,
} from '@flighthq/shape/contract';
import { createMorphShapeAnimationTarget } from '@flighthq/shape/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { MorphShape } from './morphShape.ts';

export class MorphShapeAnimationTarget extends Entity {
  declare readonly raw: MorphShapeAnimationTargetRaw;

  constructor(raw: MorphShapeAnimationTargetRaw) {
    super(raw);
  }

  static create(shape: MorphShape | MorphShapeRaw): MorphShapeAnimationTarget {
    return new MorphShapeAnimationTarget(createMorphShapeAnimationTarget(shape instanceof Entity ? shape.raw : shape));
  }

  static override from(raw: MorphShapeAnimationTargetRaw): MorphShapeAnimationTarget {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MorphShapeAnimationTarget(raw);
    if (wrapper instanceof MorphShapeAnimationTarget) return wrapper;
    throw new TypeError('Cannot create MorphShapeAnimationTarget: the entity already has a different wrapper');
  }

  get shape(): MorphShape {
    const raw = this.raw.shape;
    return MorphShape.from(raw);
  }

  set shape(value: MorphShape | MorphShapeRaw) {
    this.raw.shape = value instanceof Entity ? value.raw : value;
  }
}
