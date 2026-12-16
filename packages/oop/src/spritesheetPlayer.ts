import type { Signal } from '@flighthq/signals/contract';
import type {
  Spritesheet as SpritesheetRaw,
  SpritesheetAnimation as SpritesheetAnimationRaw,
  SpritesheetPlayer as SpritesheetPlayerRaw,
} from '@flighthq/spritesheet/contract';
import {
  acquireSpritesheetPlayer,
  cloneSpritesheetPlayer,
  createSpritesheetPlayer,
  disposeSpritesheetPlayer,
  getSpritesheetPlayerFrame,
  getSpritesheetPlayerFrameAt,
  pauseSpritesheetPlayer,
  playSpritesheetAnimation,
  releaseSpritesheetPlayer,
  resumeSpritesheetPlayer,
  seekSpritesheetPlayerToFrame,
  seekSpritesheetPlayerToTime,
  stopSpritesheetPlayer,
  updateSpritesheetPlayer,
} from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Spritesheet } from './spritesheet.ts';
import { SpritesheetAnimation } from './spritesheetAnimation.ts';
import { SpritesheetFrame } from './spritesheetFrame.ts';

export class SpritesheetPlayer extends Entity {
  declare readonly raw: SpritesheetPlayerRaw;

  constructor(raw: SpritesheetPlayerRaw = createSpritesheetPlayer()) {
    super(raw);
  }

  static acquire(): SpritesheetPlayer {
    return SpritesheetPlayer.from(acquireSpritesheetPlayer());
  }

  static create(obj?: Partial<SpritesheetPlayerRaw>): SpritesheetPlayer {
    return new SpritesheetPlayer(createSpritesheetPlayer(obj));
  }

  static override from(raw: SpritesheetPlayerRaw): SpritesheetPlayer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetPlayer(raw);
    if (wrapper instanceof SpritesheetPlayer) return wrapper;
    throw new TypeError('Cannot create SpritesheetPlayer: the entity already has a different wrapper');
  }

  get animation(): SpritesheetAnimation | null {
    const raw = this.raw.animation;
    return raw === null || raw === undefined ? raw : SpritesheetAnimation.from(raw);
  }

  set animation(value: SpritesheetAnimation | SpritesheetAnimationRaw | null) {
    this.raw.animation = value instanceof Entity ? value.raw : value;
  }

  get complete(): boolean {
    return this.raw.complete;
  }

  set complete(value: boolean) {
    this.raw.complete = value;
  }

  get elapsed(): number {
    return this.raw.elapsed;
  }

  set elapsed(value: number) {
    this.raw.elapsed = value;
  }

  get frameIndex(): number {
    return this.raw.frameIndex;
  }

  set frameIndex(value: number) {
    this.raw.frameIndex = value;
  }

  get onComplete(): Signal<void> {
    return this.raw.onComplete;
  }

  set onComplete(value: Signal<void>) {
    this.raw.onComplete = value;
  }

  get onLoop(): Signal<void> {
    return this.raw.onLoop;
  }

  set onLoop(value: Signal<void>) {
    this.raw.onLoop = value;
  }

  get paused(): boolean {
    return this.raw.paused;
  }

  set paused(value: boolean) {
    this.raw.paused = value;
  }

  get queue(): SpritesheetAnimationRaw[] {
    return this.raw.queue;
  }

  set queue(value: SpritesheetAnimationRaw[]) {
    this.raw.queue = value;
  }

  get speed(): number {
    return this.raw.speed;
  }

  set speed(value: number) {
    this.raw.speed = value;
  }

  clone(): SpritesheetPlayer {
    return SpritesheetPlayer.from(cloneSpritesheetPlayer(this.raw));
  }

  dispose(): void {
    disposeSpritesheetPlayer(this.raw);
  }

  getFrame(spritesheet: Spritesheet | Readonly<SpritesheetRaw>): SpritesheetFrame | null {
    const raw = getSpritesheetPlayerFrame(this.raw, spritesheet instanceof Entity ? spritesheet.raw : spritesheet);
    return raw === null || raw === undefined ? raw : SpritesheetFrame.from(raw);
  }

  getFrameAt(spritesheet: Spritesheet | Readonly<SpritesheetRaw>, frameOffset: number): SpritesheetFrame | null {
    const raw = getSpritesheetPlayerFrameAt(
      this.raw,
      spritesheet instanceof Entity ? spritesheet.raw : spritesheet,
      frameOffset,
    );
    return raw === null || raw === undefined ? raw : SpritesheetFrame.from(raw);
  }

  pause(): void {
    pauseSpritesheetPlayer(this.raw);
  }

  playAnimation(animation: SpritesheetAnimation | Readonly<SpritesheetAnimationRaw> | null, restart?: boolean): void {
    playSpritesheetAnimation(this.raw, animation instanceof Entity ? animation.raw : animation, restart);
  }

  release(): void {
    releaseSpritesheetPlayer(this.raw);
  }

  resume(): void {
    resumeSpritesheetPlayer(this.raw);
  }

  seekToFrame(frameIndex: number): void {
    seekSpritesheetPlayerToFrame(this.raw, frameIndex);
  }

  seekToTime(time: number): void {
    seekSpritesheetPlayerToTime(this.raw, time);
  }

  stop(): void {
    stopSpritesheetPlayer(this.raw);
  }

  update(deltaTime: number): boolean {
    return updateSpritesheetPlayer(this.raw, deltaTime);
  }
}
