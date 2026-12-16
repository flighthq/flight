import type { SketchEffect as SketchEffectRaw } from '@flighthq/effects/contract';
import { computeSketchEdgeParams, createSketchEffect } from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class SketchEffect extends Effect {
  declare readonly raw: SketchEffectRaw;

  constructor(raw: SketchEffectRaw = createSketchEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<SketchEffectRaw>, 'kind'>>): SketchEffect {
    return new SketchEffect(createSketchEffect(options));
  }

  static override from(raw: SketchEffectRaw): SketchEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof SketchEffect
        ? (new Class(raw) as SketchEffect)
        : new SketchEffect(raw);
    }
    if (wrapper instanceof SketchEffect) return wrapper;
    throw new TypeError('Cannot create SketchEffect: the entity already has a different wrapper');
  }

  override get kind(): 'SketchEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'SketchEffect') {
    this.raw.kind = value;
  }

  get strength(): number | undefined {
    return this.raw.strength;
  }

  set strength(value: number | undefined) {
    this.raw.strength = value;
  }

  computeEdgeParams(out: [number, number]): void {
    computeSketchEdgeParams(this.raw, out);
  }
}
