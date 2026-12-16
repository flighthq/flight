import type {
  AnimationClip as AnimationClipRaw,
  AnimationClipEvent as AnimationClipEventRaw,
  AnimationLoopMode,
  AnimationPlayer as AnimationPlayerRaw,
} from '@flighthq/animation/contract';
import {
  advanceAnimationPlayer,
  cloneAnimationPlayer,
  createAnimationPlayer,
  enableAnimationPlayerSignals,
  getAnimationPlayerNormalizedTime,
  playAnimationPlayer,
  seekAnimationPlayer,
  stopAnimationPlayer,
} from '@flighthq/animation/contract';
import type { Signal } from '@flighthq/signals/contract';

import { AnimationClip } from './animationClip.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationPlayer extends Entity {
  declare readonly raw: AnimationPlayerRaw;

  constructor(raw: AnimationPlayerRaw) {
    super(raw);
  }

  static create(
    clip: AnimationClip | AnimationClipRaw,
    opts?: Readonly<{
      loop?: boolean;
      loopMode?: AnimationLoopMode;
      playing?: boolean;
      repeatCount?: number;
      speed?: number;
      time?: number;
    }>,
  ): AnimationPlayer {
    return new AnimationPlayer(createAnimationPlayer(clip instanceof Entity ? clip.raw : clip, opts));
  }

  static override from(raw: AnimationPlayerRaw): AnimationPlayer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationPlayer(raw);
    if (wrapper instanceof AnimationPlayer) return wrapper;
    throw new TypeError('Cannot create AnimationPlayer: the entity already has a different wrapper');
  }

  get clip(): AnimationClip {
    const raw = this.raw.clip;
    return AnimationClip.from(raw);
  }

  set clip(value: AnimationClip | AnimationClipRaw) {
    this.raw.clip = value instanceof Entity ? value.raw : value;
  }

  get loop(): boolean {
    return this.raw.loop;
  }

  set loop(value: boolean) {
    this.raw.loop = value;
  }

  get loopMode(): AnimationLoopMode | undefined {
    return this.raw.loopMode;
  }

  set loopMode(value: AnimationLoopMode | undefined) {
    this.raw.loopMode = value;
  }

  get normalizedTime(): number {
    return getAnimationPlayerNormalizedTime(this.raw);
  }

  get onEvent(): Signal<Readonly<AnimationClipEventRaw>> | null | undefined {
    return this.raw.onEvent;
  }

  set onEvent(value: Signal<Readonly<AnimationClipEventRaw>> | null | undefined) {
    this.raw.onEvent = value;
  }

  get onFinished(): Signal<void> | null | undefined {
    return this.raw.onFinished;
  }

  set onFinished(value: Signal<void> | null | undefined) {
    this.raw.onFinished = value;
  }

  get onLooped(): Signal<void> | null | undefined {
    return this.raw.onLooped;
  }

  set onLooped(value: Signal<void> | null | undefined) {
    this.raw.onLooped = value;
  }

  get playing(): boolean {
    return this.raw.playing;
  }

  set playing(value: boolean) {
    this.raw.playing = value;
  }

  get repeatCount(): number | undefined {
    return this.raw.repeatCount;
  }

  set repeatCount(value: number | undefined) {
    this.raw.repeatCount = value;
  }

  get speed(): number {
    return this.raw.speed;
  }

  set speed(value: number) {
    this.raw.speed = value;
  }

  get time(): number {
    return this.raw.time;
  }

  set time(value: number) {
    this.raw.time = value;
  }

  advance(dt: number): void {
    advanceAnimationPlayer(this.raw, dt);
  }

  clone(): AnimationPlayer {
    return AnimationPlayer.from(cloneAnimationPlayer(this.raw));
  }

  enableSignals(): void {
    enableAnimationPlayerSignals(this.raw);
  }

  play(): void {
    playAnimationPlayer(this.raw);
  }

  seek(time: number): void {
    seekAnimationPlayer(this.raw, time);
  }

  stop(): void {
    stopAnimationPlayer(this.raw);
  }
}
