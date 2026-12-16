import type {
  AnimationChannel as AnimationChannelRaw,
  AnimationLayer,
  AnimationLayerOptions,
  AnimationPlayer as AnimationPlayerRaw,
  AnimationStateMachine as AnimationStateMachineRaw,
  AnimationStateMachineChannel,
  AnimationStateMachineState as AnimationStateMachineStateRaw,
} from '@flighthq/animation/contract';
import {
  advanceAnimationStateMachine,
  createAnimationStateMachine,
  createAnimationStateMachineLayer,
  getAnimationStateMachineCurrentState,
  isAnimationStateMachineTransitioning,
  sampleAnimationStateMachine,
  sampleAnimationStateMachineChannel,
  transitionAnimationStateMachine,
} from '@flighthq/animation/contract';

import { AnimationStateMachineState } from './animationStateMachineState.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationStateMachine extends Entity {
  declare readonly raw: AnimationStateMachineRaw;

  constructor(raw: AnimationStateMachineRaw) {
    super(raw);
  }

  static create(
    states: readonly AnimationStateMachineStateRaw[],
    initialState?: string | number,
  ): AnimationStateMachine {
    return new AnimationStateMachine(createAnimationStateMachine(states, initialState));
  }

  static override from(raw: AnimationStateMachineRaw): AnimationStateMachine {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationStateMachine(raw);
    if (wrapper instanceof AnimationStateMachine) return wrapper;
    throw new TypeError('Cannot create AnimationStateMachine: the entity already has a different wrapper');
  }

  get advanceScratch(): AnimationPlayerRaw[] {
    return this.raw.advanceScratch;
  }

  set advanceScratch(value: AnimationPlayerRaw[]) {
    this.raw.advanceScratch = value;
  }

  get channels(): readonly Readonly<AnimationStateMachineChannel>[] {
    return this.raw.channels;
  }

  set channels(value: readonly Readonly<AnimationStateMachineChannel>[]) {
    this.raw.channels = value;
  }

  get currentState(): Readonly<AnimationStateMachineState> {
    return AnimationStateMachineState.from(getAnimationStateMachineCurrentState(this.raw));
  }

  get currentStateIndex(): number {
    return this.raw.currentStateIndex;
  }

  set currentStateIndex(value: number) {
    this.raw.currentStateIndex = value;
  }

  get fromSample(): Float32Array {
    return this.raw.fromSample;
  }

  set fromSample(value: Float32Array) {
    this.raw.fromSample = value;
  }

  get states(): readonly AnimationStateMachineStateRaw[] {
    return this.raw.states;
  }

  set states(value: readonly AnimationStateMachineStateRaw[]) {
    this.raw.states = value;
  }

  get toSample(): Float32Array {
    return this.raw.toSample;
  }

  set toSample(value: Float32Array) {
    this.raw.toSample = value;
  }

  get transitionCurve(): AnimationStateMachineRaw['transitionCurve'] {
    return this.raw.transitionCurve;
  }

  set transitionCurve(value: AnimationStateMachineRaw['transitionCurve']) {
    this.raw.transitionCurve = value;
  }

  get transitionDuration(): number {
    return this.raw.transitionDuration;
  }

  set transitionDuration(value: number) {
    this.raw.transitionDuration = value;
  }

  get transitionElapsed(): number {
    return this.raw.transitionElapsed;
  }

  set transitionElapsed(value: number) {
    this.raw.transitionElapsed = value;
  }

  get transitionFromStateIndex(): number | null {
    return this.raw.transitionFromStateIndex;
  }

  set transitionFromStateIndex(value: number | null) {
    this.raw.transitionFromStateIndex = value;
  }

  get transitionToStateIndex(): number | null {
    return this.raw.transitionToStateIndex;
  }

  set transitionToStateIndex(value: number | null) {
    this.raw.transitionToStateIndex = value;
  }

  get transitionWeight(): number {
    return this.raw.transitionWeight;
  }

  set transitionWeight(value: number) {
    this.raw.transitionWeight = value;
  }

  advance(dt: number): void {
    advanceAnimationStateMachine(this.raw, dt);
  }

  createLayer(options?: Readonly<AnimationLayerOptions>): AnimationLayer {
    return createAnimationStateMachineLayer(this.raw, options);
  }

  isTransitioning(): boolean {
    return isAnimationStateMachineTransitioning(this.raw);
  }

  sample(
    visit: (sampled: Readonly<Float32Array>, channel: Readonly<AnimationChannelRaw>, index: number) => void,
    out: Float32Array,
  ): void {
    sampleAnimationStateMachine(out, this.raw, visit);
  }

  sampleChannel(channelIndex: number, out: Float32Array): boolean {
    return sampleAnimationStateMachineChannel(out, this.raw, channelIndex);
  }

  transition(toState: string | number, duration: number, curve?: (t: number) => number): boolean {
    return transitionAnimationStateMachine(this.raw, toState, duration, curve);
  }
}
