import type { Clock as ClockRaw, ClockOptions } from '@flighthq/clock/contract';
import {
  addClockChild,
  advanceClock,
  createChildClock,
  createClock,
  disposeClock,
  enableClockSignals,
  getClockEffectiveScale,
  getClockParent,
  isClockEffectivelyPaused,
  pauseClock,
  removeClockChild,
  resetClock,
  resumeClock,
  setClockScale,
} from '@flighthq/clock/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Clock extends Entity {
  declare readonly raw: ClockRaw;

  constructor(raw: ClockRaw = createClock()) {
    super(raw);
  }

  static create(): Clock {
    return new Clock(createClock());
  }

  static override from(raw: ClockRaw): Clock {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Clock(raw);
    if (wrapper instanceof Clock) return wrapper;
    throw new TypeError('Cannot create Clock: the entity already has a different wrapper');
  }

  get children(): ClockRaw[] {
    return this.raw.children;
  }

  set children(value: ClockRaw[]) {
    this.raw.children = value;
  }

  get deltaTime(): number {
    return this.raw.deltaTime;
  }

  set deltaTime(value: number) {
    this.raw.deltaTime = value;
  }

  get effectiveScale(): number {
    return getClockEffectiveScale(this.raw);
  }

  get elapsed(): number {
    return this.raw.elapsed;
  }

  set elapsed(value: number) {
    this.raw.elapsed = value;
  }

  get onTick(): Signal<number> | null {
    return this.raw.onTick;
  }

  set onTick(value: Signal<number> | null) {
    this.raw.onTick = value;
  }

  get parent(): Clock | null {
    const raw = this.raw.parent;
    return raw === null || raw === undefined ? raw : Clock.from(raw);
  }

  set parent(value: Clock | ClockRaw | null) {
    this.raw.parent = value instanceof Entity ? value.raw : value;
  }

  get paused(): boolean {
    return this.raw.paused;
  }

  set paused(value: boolean) {
    this.raw.paused = value;
  }

  get scale(): number {
    return this.raw.scale;
  }

  set scale(scale: number) {
    setClockScale(this.raw, scale);
  }

  addChild(child: Clock | ClockRaw): void {
    addClockChild(this.raw, child instanceof Entity ? child.raw : child);
  }

  advance(deltaTime: number): void {
    advanceClock(this.raw, deltaTime);
  }

  createChild(options?: Readonly<ClockOptions>): Clock {
    return Clock.from(createChildClock(this.raw, options));
  }

  dispose(): void {
    disposeClock(this.raw);
  }

  enableSignals(): Signal<number> {
    return enableClockSignals(this.raw);
  }

  getParent(): Clock | null {
    const raw = getClockParent(this.raw);
    return raw === null || raw === undefined ? raw : Clock.from(raw);
  }

  isEffectivelyPaused(): boolean {
    return isClockEffectivelyPaused(this.raw);
  }

  pause(): void {
    pauseClock(this.raw);
  }

  removeChild(child: Clock | ClockRaw): void {
    removeClockChild(this.raw, child instanceof Entity ? child.raw : child);
  }

  reset(): void {
    resetClock(this.raw);
  }

  resume(): void {
    resumeClock(this.raw);
  }
}
