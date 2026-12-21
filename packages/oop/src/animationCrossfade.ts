import type {
  AnimationChannel as AnimationChannelRaw,
  AnimationCrossfade as AnimationCrossfadeRaw,
  AnimationCrossfadeChannel,
  AnimationCrossfadeOptions,
  AnimationPlayer as AnimationPlayerRaw,
} from '@flighthq/animation/contract';
import {
  advanceAnimationCrossfade,
  createAnimationCrossfade,
  isAnimationCrossfadeComplete,
  sampleAnimationCrossfade,
} from '@flighthq/animation/contract';

import { AnimationPlayer } from './animationPlayer.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationCrossfade extends Entity {
  declare readonly raw: AnimationCrossfadeRaw;

  constructor(raw: AnimationCrossfadeRaw) {
    super(raw);
  }

  static create(
    from: AnimationPlayer | AnimationPlayerRaw,
    to: AnimationPlayer | AnimationPlayerRaw,
    duration: number,
    opts?: Readonly<AnimationCrossfadeOptions>,
  ): AnimationCrossfade {
    return new AnimationCrossfade(
      createAnimationCrossfade(
        from instanceof Entity ? from.raw : from,
        to instanceof Entity ? to.raw : to,
        duration,
        opts,
      ),
    );
  }

  static override from(raw: AnimationCrossfadeRaw): AnimationCrossfade {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationCrossfade(raw);
    if (wrapper instanceof AnimationCrossfade) return wrapper;
    throw new TypeError('Cannot create AnimationCrossfade: the entity already has a different wrapper');
  }

  get channels(): readonly Readonly<AnimationCrossfadeChannel>[] {
    return this.raw.channels;
  }

  set channels(value: readonly Readonly<AnimationCrossfadeChannel>[]) {
    this.raw.channels = value;
  }

  get curve(): AnimationCrossfadeRaw['curve'] {
    return this.raw.curve;
  }

  set curve(value: AnimationCrossfadeRaw['curve']) {
    this.raw.curve = value;
  }

  get duration(): number {
    return this.raw.duration;
  }

  set duration(value: number) {
    this.raw.duration = value;
  }

  get elapsed(): number {
    return this.raw.elapsed;
  }

  set elapsed(value: number) {
    this.raw.elapsed = value;
  }

  get fromSample(): Float64Array {
    return this.raw.fromSample;
  }

  set fromSample(value: Float64Array) {
    this.raw.fromSample = value;
  }

  get to(): AnimationPlayer {
    const raw = this.raw.to;
    return AnimationPlayer.from(raw);
  }

  set to(value: AnimationPlayer | AnimationPlayerRaw) {
    this.raw.to = value instanceof Entity ? value.raw : value;
  }

  get toSample(): Float64Array {
    return this.raw.toSample;
  }

  set toSample(value: Float64Array) {
    this.raw.toSample = value;
  }

  get weight(): number {
    return this.raw.weight;
  }

  set weight(value: number) {
    this.raw.weight = value;
  }

  advance(dt: number): void {
    advanceAnimationCrossfade(this.raw, dt);
  }

  isComplete(): boolean {
    return isAnimationCrossfadeComplete(this.raw);
  }

  sample(
    visit: (sampled: Readonly<Float64Array>, channel: Readonly<AnimationChannelRaw>, index: number) => void,
    out: Float64Array,
  ): void {
    sampleAnimationCrossfade(out, this.raw, visit);
  }
}
