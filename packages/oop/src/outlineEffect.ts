import type { OutlineEffect as OutlineEffectRaw } from '@flighthq/effects/contract';
import {
  computeOutlineEdgeParams,
  computeOutlineThicknessPx,
  createOutlineEffect,
  getOutlineEffectPadding,
} from '@flighthq/effects/contract';
import type { EntityWithoutRuntime } from '@flighthq/entity/contract';
import type { EffectPadding } from '@flighthq/render/contract';

import { Effect } from './effect.ts';
import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';

export class OutlineEffect extends Effect {
  declare readonly raw: OutlineEffectRaw;

  constructor(raw: OutlineEffectRaw = createOutlineEffect()) {
    super(raw);
  }

  static create(options?: Readonly<Omit<EntityWithoutRuntime<OutlineEffectRaw>, 'kind'>>): OutlineEffect {
    return new OutlineEffect(createOutlineEffect(options));
  }

  static override from(raw: OutlineEffectRaw): OutlineEffect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof OutlineEffect
        ? (new Class(raw) as OutlineEffect)
        : new OutlineEffect(raw);
    }
    if (wrapper instanceof OutlineEffect) return wrapper;
    throw new TypeError('Cannot create OutlineEffect: the entity already has a different wrapper');
  }

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  override get kind(): 'OutlineEffect' {
    return this.raw.kind;
  }

  override set kind(value: 'OutlineEffect') {
    this.raw.kind = value;
  }

  get padding(): EffectPadding {
    return getOutlineEffectPadding(this.raw);
  }

  get thickness(): number | undefined {
    return this.raw.thickness;
  }

  set thickness(value: number | undefined) {
    this.raw.thickness = value;
  }

  get threshold(): number | undefined {
    return this.raw.threshold;
  }

  set threshold(value: number | undefined) {
    this.raw.threshold = value;
  }

  computeEdgeParams(out: [number, number, number, number, number, number]): void {
    computeOutlineEdgeParams(this.raw, out);
  }

  computeThicknessPx(): number {
    return computeOutlineThicknessPx(this.raw);
  }
}
