import type {
  AnimationChannel as AnimationChannelRaw,
  AnimationClip as AnimationClipRaw,
  AnimationClipEvent as AnimationClipEventRaw,
} from '@flighthq/animation/contract';
import {
  cloneAnimationClip,
  createAnimationClip,
  getAnimationClipDuration,
  sampleAnimationClip,
} from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationClip extends Entity {
  declare readonly raw: AnimationClipRaw;

  constructor(raw: AnimationClipRaw) {
    super(raw);
  }

  static create(
    channels: AnimationChannelRaw[],
    duration?: number,
    events?: readonly AnimationClipEventRaw[],
  ): AnimationClip {
    return new AnimationClip(createAnimationClip(channels, duration, events));
  }

  static override from(raw: AnimationClipRaw): AnimationClip {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationClip(raw);
    if (wrapper instanceof AnimationClip) return wrapper;
    throw new TypeError('Cannot create AnimationClip: the entity already has a different wrapper');
  }

  get channels(): AnimationChannelRaw[] {
    return this.raw.channels;
  }

  set channels(value: AnimationChannelRaw[]) {
    this.raw.channels = value;
  }

  get duration(): number {
    return this.raw.duration;
  }

  set duration(value: number) {
    this.raw.duration = value;
  }

  get events(): AnimationClipEventRaw[] {
    return this.raw.events;
  }

  set events(value: AnimationClipEventRaw[]) {
    this.raw.events = value;
  }

  clone(): AnimationClip {
    return AnimationClip.from(cloneAnimationClip(this.raw));
  }

  getDuration(): number {
    return getAnimationClipDuration(this.raw);
  }

  sample(
    time: number,
    visit: (sampled: Readonly<Float32Array>, channel: Readonly<AnimationChannelRaw>, index: number) => void,
    out: Float32Array,
  ): void {
    sampleAnimationClip(out, this.raw, time, visit);
  }
}
