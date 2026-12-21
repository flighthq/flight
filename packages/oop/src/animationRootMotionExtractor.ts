import type {
  AnimationChannel as AnimationChannelRaw,
  AnimationClip as AnimationClipRaw,
  AnimationRootMotionExtractor as AnimationRootMotionExtractorRaw,
} from '@flighthq/animation/contract';
import { createAnimationRootMotionExtractor } from '@flighthq/animation/contract';

import { AnimationChannel } from './animationChannel.ts';
import { AnimationClip } from './animationClip.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationRootMotionExtractor extends Entity {
  declare readonly raw: AnimationRootMotionExtractorRaw;

  constructor(raw: AnimationRootMotionExtractorRaw) {
    super(raw);
  }

  static create(clip: AnimationClip | Readonly<AnimationClipRaw>, channelIndex: number): AnimationRootMotionExtractor {
    return new AnimationRootMotionExtractor(
      createAnimationRootMotionExtractor(clip instanceof Entity ? clip.raw : clip, channelIndex),
    );
  }

  static override from(raw: AnimationRootMotionExtractorRaw): AnimationRootMotionExtractor {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationRootMotionExtractor(raw);
    if (wrapper instanceof AnimationRootMotionExtractor) return wrapper;
    throw new TypeError('Cannot create AnimationRootMotionExtractor: the entity already has a different wrapper');
  }

  get channel(): AnimationChannel {
    const raw = this.raw.channel;
    return AnimationChannel.from(raw);
  }

  set channel(value: AnimationChannel | AnimationChannelRaw) {
    this.raw.channel = value instanceof Entity ? value.raw : value;
  }

  get channelIndex(): number {
    return this.raw.channelIndex;
  }

  set channelIndex(value: number) {
    this.raw.channelIndex = value;
  }

  get clip(): AnimationClip {
    const raw = this.raw.clip;
    return AnimationClip.from(raw);
  }

  set clip(value: AnimationClip | AnimationClipRaw) {
    this.raw.clip = value instanceof Entity ? value.raw : value;
  }

  get cycleDelta(): Float64Array {
    return this.raw.cycleDelta;
  }

  set cycleDelta(value: Float64Array) {
    this.raw.cycleDelta = value;
  }

  get fromMotion(): Float64Array {
    return this.raw.fromMotion;
  }

  set fromMotion(value: Float64Array) {
    this.raw.fromMotion = value;
  }

  get fromSample(): Float64Array {
    return this.raw.fromSample;
  }

  set fromSample(value: Float64Array) {
    this.raw.fromSample = value;
  }

  get powerScratch(): Float64Array {
    return this.raw.powerScratch;
  }

  set powerScratch(value: Float64Array) {
    this.raw.powerScratch = value;
  }

  get startSample(): Float64Array {
    return this.raw.startSample;
  }

  set startSample(value: Float64Array) {
    this.raw.startSample = value;
  }

  get toMotion(): Float64Array {
    return this.raw.toMotion;
  }

  set toMotion(value: Float64Array) {
    this.raw.toMotion = value;
  }

  get toSample(): Float64Array {
    return this.raw.toSample;
  }

  set toSample(value: Float64Array) {
    this.raw.toSample = value;
  }
}
