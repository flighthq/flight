import type {
  AnimationBlendTree as AnimationBlendTreeRaw,
  AnimationChannel as AnimationChannelRaw,
  AnimationLayer,
  AnimationLayerStack as AnimationLayerStackRaw,
  AnimationLayerStackChannel,
  AnimationPlayer as AnimationPlayerRaw,
  AnimationStateMachine as AnimationStateMachineRaw,
} from '@flighthq/animation/contract';
import {
  advanceAnimationLayerStack,
  createAnimationLayerStack,
  sampleAnimationLayerStack,
  sampleAnimationLayerStackChannel,
  setAnimationLayerWeight,
} from '@flighthq/animation/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationLayerStack extends Entity {
  declare readonly raw: AnimationLayerStackRaw;

  constructor(raw: AnimationLayerStackRaw) {
    super(raw);
  }

  static create(layers: readonly AnimationLayer[]): AnimationLayerStack {
    return new AnimationLayerStack(createAnimationLayerStack(layers));
  }

  static override from(raw: AnimationLayerStackRaw): AnimationLayerStack {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationLayerStack(raw);
    if (wrapper instanceof AnimationLayerStack) return wrapper;
    throw new TypeError('Cannot create AnimationLayerStack: the entity already has a different wrapper');
  }

  get advanceScratch(): AnimationPlayerRaw[] {
    return this.raw.advanceScratch;
  }

  set advanceScratch(value: AnimationPlayerRaw[]) {
    this.raw.advanceScratch = value;
  }

  get blendTrees(): readonly AnimationBlendTreeRaw[] {
    return this.raw.blendTrees;
  }

  set blendTrees(value: readonly AnimationBlendTreeRaw[]) {
    this.raw.blendTrees = value;
  }

  get channels(): readonly Readonly<AnimationLayerStackChannel>[] {
    return this.raw.channels;
  }

  set channels(value: readonly Readonly<AnimationLayerStackChannel>[]) {
    this.raw.channels = value;
  }

  get layers(): readonly AnimationLayer[] {
    return this.raw.layers;
  }

  set layers(value: readonly AnimationLayer[]) {
    this.raw.layers = value;
  }

  get sampleScratch(): Float32Array {
    return this.raw.sampleScratch;
  }

  set sampleScratch(value: Float32Array) {
    this.raw.sampleScratch = value;
  }

  get stateMachines(): readonly AnimationStateMachineRaw[] {
    return this.raw.stateMachines;
  }

  set stateMachines(value: readonly AnimationStateMachineRaw[]) {
    this.raw.stateMachines = value;
  }

  advance(dt: number): void {
    advanceAnimationLayerStack(this.raw, dt);
  }

  sample(
    visit: (sampled: Readonly<Float32Array>, channel: Readonly<AnimationChannelRaw>, index: number) => void,
    out: Float32Array,
  ): void {
    sampleAnimationLayerStack(out, this.raw, visit);
  }

  sampleChannel(channelIndex: number, out: Float32Array): boolean {
    return sampleAnimationLayerStackChannel(out, this.raw, channelIndex);
  }

  setWeight(layerIndex: number, weight: number): boolean {
    return setAnimationLayerWeight(this.raw, layerIndex, weight);
  }
}
