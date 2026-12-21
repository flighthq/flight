import type { AnimationSampleAccumulator as AnimationSampleAccumulatorRaw } from '@flighthq/animation/contract';
import {
  accumulateAnimationSample,
  createAnimationSampleAccumulator,
  resetAnimationSampleAccumulator,
} from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationSampleAccumulator extends Entity {
  declare readonly raw: AnimationSampleAccumulatorRaw;

  constructor(raw: AnimationSampleAccumulatorRaw) {
    super(raw);
  }

  static create(components: number, quaternion?: boolean): AnimationSampleAccumulator {
    return new AnimationSampleAccumulator(createAnimationSampleAccumulator(components, quaternion));
  }

  static override from(raw: AnimationSampleAccumulatorRaw): AnimationSampleAccumulator {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationSampleAccumulator(raw);
    if (wrapper instanceof AnimationSampleAccumulator) return wrapper;
    throw new TypeError('Cannot create AnimationSampleAccumulator: the entity already has a different wrapper');
  }

  get components(): number {
    return this.raw.components;
  }

  set components(value: number) {
    this.raw.components = value;
  }

  get quaternion(): boolean {
    return this.raw.quaternion;
  }

  set quaternion(value: boolean) {
    this.raw.quaternion = value;
  }

  get values(): Float64Array {
    return this.raw.values;
  }

  set values(value: Float64Array) {
    this.raw.values = value;
  }

  get weight(): number {
    return this.raw.weight;
  }

  set weight(value: number) {
    this.raw.weight = value;
  }

  accumulate(sample: ArrayLike<number>, weight: number): void {
    accumulateAnimationSample(this.raw, sample, weight);
  }

  reset(): void {
    resetAnimationSampleAccumulator(this.raw);
  }
}
