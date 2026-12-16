import type { EasingFunction } from '@flighthq/easing/contract';
import type {
  NumericProps,
  StopTweenOptions,
  Tween,
  TweenManager as TweenManagerRaw,
  TweenManagerOptions,
  TweenOptions,
  TweenStaggerOptions,
} from '@flighthq/tween/contract';
import {
  applyTween,
  createTweenManager,
  createTweenStagger,
  createTweenTimer,
  getActiveTweenCount,
  getTweensOf,
  hasTweensOf,
  killTweensOfProperty,
  pauseAllTweens,
  pauseTweens,
  resetAllTweens,
  resumeAllTweens,
  resumeTweens,
  stopAllTweens,
  stopTweens,
  updateTweens,
} from '@flighthq/tween/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TweenManager extends Entity {
  declare readonly raw: TweenManagerRaw;

  constructor(raw: TweenManagerRaw = createTweenManager()) {
    super(raw);
  }

  static create(options?: Readonly<TweenManagerOptions>): TweenManager {
    return new TweenManager(createTweenManager(options));
  }

  static override from(raw: TweenManagerRaw): TweenManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TweenManager(raw);
    if (wrapper instanceof TweenManager) return wrapper;
    throw new TypeError('Cannot create TweenManager: the entity already has a different wrapper');
  }

  get __brand(): 'TweenManager' {
    return this.raw.__brand;
  }

  get activeCount(): number {
    return getActiveTweenCount(this.raw);
  }

  get defaultEase(): EasingFunction {
    return this.raw.defaultEase;
  }

  set defaultEase(value: EasingFunction) {
    this.raw.defaultEase = value;
  }

  get tweens(): Map<object, Tween<any>[]> {
    return this.raw.tweens;
  }

  set tweens(value: Map<object, Tween<any>[]>) {
    this.raw.tweens = value;
  }

  apply<T extends object>(target: T, propertyMap: Readonly<NumericProps<T>>): void {
    applyTween(this.raw, target, propertyMap);
  }

  /**
   * Batch-tween an array of targets with staggered start delays.
   * Returns the array of created tweens in the same order as `targets`.
   *
   * Each tween inherits `options` but gets an additional `delay` equal to its position in the
   * stagger sequence (plus any `options.delay` already set).
   */
  createStagger<T extends object>(
    targets: readonly T[],
    duration: number,
    propertyMap: Readonly<NumericProps<T>>,
    stagger?: Readonly<TweenStaggerOptions>,
    options?: Readonly<TweenOptions>,
  ): Tween<T>[] {
    return createTweenStagger(this.raw, targets, duration, propertyMap, stagger, options);
  }

  createTimer(duration: number, options?: Readonly<TweenOptions>): Tween<object> {
    return createTweenTimer(this.raw, duration, options);
  }

  getsOf(target: object): readonly Tween<any>[] {
    return getTweensOf(this.raw, target);
  }

  hassOf(target: object): boolean {
    return hasTweensOf(this.raw, target);
  }

  killsOfProperty(key: string): void {
    killTweensOfProperty(this.raw, key);
  }

  pauseAlls(): void {
    pauseAllTweens(this.raw);
  }

  pauses(target: object): void {
    pauseTweens(this.raw, target);
  }

  resetAlls(): void {
    resetAllTweens(this.raw);
  }

  resumeAlls(): void {
    resumeAllTweens(this.raw);
  }

  resumes(target: object): void {
    resumeTweens(this.raw, target);
  }

  stopAlls(options?: Readonly<StopTweenOptions>): void {
    stopAllTweens(this.raw, options);
  }

  stops(target: object, propertyMap?: Readonly<NumericProps<any>>, options?: Readonly<StopTweenOptions>): void {
    stopTweens(this.raw, target, propertyMap, options);
  }

  updates(deltaTime: number): void {
    updateTweens(this.raw, deltaTime);
  }
}
