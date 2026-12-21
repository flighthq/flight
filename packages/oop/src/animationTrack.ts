import type {
  AnimationInterpolation,
  AnimationTrack as AnimationTrackRaw,
  AnimationTrackValidationDiagnostic,
} from '@flighthq/animation/contract';
import {
  cloneAnimationTrack,
  createAnimationTrack,
  sampleAnimationTrack,
  trimAnimationTrack,
  validateAnimationTrack,
} from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationTrack extends Entity {
  declare readonly raw: AnimationTrackRaw;

  constructor(raw: AnimationTrackRaw) {
    super(raw);
  }

  static create(opts: {
    times: ArrayLike<number>;
    values: ArrayLike<number>;
    components?: number;
    interpolation?: AnimationInterpolation;
    quaternion?: boolean;
    easing?: AnimationTrackRaw['easing'];
    segmentEasings?: AnimationTrackRaw['segmentEasings'];
  }): AnimationTrack {
    return new AnimationTrack(createAnimationTrack(opts));
  }

  static override from(raw: AnimationTrackRaw): AnimationTrack {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationTrack(raw);
    if (wrapper instanceof AnimationTrack) return wrapper;
    throw new TypeError('Cannot create AnimationTrack: the entity already has a different wrapper');
  }

  get components(): number {
    return this.raw.components;
  }

  set components(value: number) {
    this.raw.components = value;
  }

  get easing(): AnimationTrackRaw['easing'] {
    return this.raw.easing;
  }

  set easing(value: AnimationTrackRaw['easing']) {
    this.raw.easing = value;
  }

  get interpolation(): AnimationInterpolation {
    return this.raw.interpolation;
  }

  set interpolation(value: AnimationInterpolation) {
    this.raw.interpolation = value;
  }

  get quaternion(): boolean {
    return this.raw.quaternion;
  }

  set quaternion(value: boolean) {
    this.raw.quaternion = value;
  }

  get segmentEasings(): AnimationTrackRaw['segmentEasings'] {
    return this.raw.segmentEasings;
  }

  set segmentEasings(value: AnimationTrackRaw['segmentEasings']) {
    this.raw.segmentEasings = value;
  }

  get times(): ArrayLike<number> {
    return this.raw.times;
  }

  set times(value: ArrayLike<number>) {
    this.raw.times = value;
  }

  get values(): ArrayLike<number> {
    return this.raw.values;
  }

  set values(value: ArrayLike<number>) {
    this.raw.values = value;
  }

  clone(): AnimationTrack {
    return AnimationTrack.from(cloneAnimationTrack(this.raw));
  }

  sample(t: number, out: Float64Array): void {
    sampleAnimationTrack(out, this.raw, t);
  }

  trim(startTime: number, endTime: number): AnimationTrack {
    return AnimationTrack.from(trimAnimationTrack(this.raw, startTime, endTime));
  }

  validate(): AnimationTrackValidationDiagnostic[] | null {
    return validateAnimationTrack(this.raw);
  }
}
