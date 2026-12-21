import type {
  AnimationBlendTree as AnimationBlendTreeRaw,
  AnimationBlendTreeChannel,
  AnimationBlendTreeInput as AnimationBlendTreeInputRaw,
  AnimationChannel as AnimationChannelRaw,
  AnimationLayer,
  AnimationLayerOptions,
  AnimationPlayer as AnimationPlayerRaw,
} from '@flighthq/animation/contract';
import {
  advanceAnimationBlendTree,
  createAnimationBlendTree,
  createAnimationBlendTreeLayer,
  sampleAnimationBlendTree,
  sampleAnimationBlendTreeChannel,
  setAnimationBlendTreeInputWeight,
} from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationBlendTree extends Entity {
  declare readonly raw: AnimationBlendTreeRaw;

  constructor(raw: AnimationBlendTreeRaw) {
    super(raw);
  }

  static create(inputs: readonly AnimationBlendTreeInputRaw[]): AnimationBlendTree {
    return new AnimationBlendTree(createAnimationBlendTree(inputs));
  }

  static override from(raw: AnimationBlendTreeRaw): AnimationBlendTree {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationBlendTree(raw);
    if (wrapper instanceof AnimationBlendTree) return wrapper;
    throw new TypeError('Cannot create AnimationBlendTree: the entity already has a different wrapper');
  }

  get channels(): readonly Readonly<AnimationBlendTreeChannel>[] {
    return this.raw.channels;
  }

  set channels(value: readonly Readonly<AnimationBlendTreeChannel>[]) {
    this.raw.channels = value;
  }

  get inputs(): readonly AnimationBlendTreeInputRaw[] {
    return this.raw.inputs;
  }

  set inputs(value: readonly AnimationBlendTreeInputRaw[]) {
    this.raw.inputs = value;
  }

  get players(): readonly AnimationPlayerRaw[] {
    return this.raw.players;
  }

  set players(value: readonly AnimationPlayerRaw[]) {
    this.raw.players = value;
  }

  get sampleScratch(): Float64Array {
    return this.raw.sampleScratch;
  }

  set sampleScratch(value: Float64Array) {
    this.raw.sampleScratch = value;
  }

  advance(dt: number): void {
    advanceAnimationBlendTree(this.raw, dt);
  }

  createLayer(options?: Readonly<AnimationLayerOptions>): AnimationLayer {
    return createAnimationBlendTreeLayer(this.raw, options);
  }

  sample(
    visit: (sampled: Readonly<Float64Array>, channel: Readonly<AnimationChannelRaw>, index: number) => void,
    out: Float64Array,
  ): void {
    sampleAnimationBlendTree(out, this.raw, visit);
  }

  sampleChannel(channelIndex: number, out: Float64Array): boolean {
    return sampleAnimationBlendTreeChannel(out, this.raw, channelIndex);
  }

  setInputWeight(inputIndex: number, weight: number): boolean {
    return setAnimationBlendTreeInputWeight(this.raw, inputIndex, weight);
  }
}
