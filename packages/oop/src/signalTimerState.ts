import type { SignalTimer, SignalTimerState as SignalTimerStateRaw, TimerId } from '@flighthq/signals/contract';
import {
  advanceSignalTimers,
  clearSignalTimeout,
  createSignalTimerState,
  setSignalTimeout,
} from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SignalTimerState extends Entity {
  declare readonly raw: SignalTimerStateRaw;

  constructor(raw: SignalTimerStateRaw = createSignalTimerState()) {
    super(raw);
  }

  static create(): SignalTimerState {
    return new SignalTimerState(createSignalTimerState());
  }

  static override from(raw: SignalTimerStateRaw): SignalTimerState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SignalTimerState(raw);
    if (wrapper instanceof SignalTimerState) return wrapper;
    throw new TypeError('Cannot create SignalTimerState: the entity already has a different wrapper');
  }

  get nextId(): number {
    return this.raw.nextId;
  }

  set nextId(value: number) {
    this.raw.nextId = value;
  }

  get nowMs(): number {
    return this.raw.nowMs;
  }

  set nowMs(value: number) {
    this.raw.nowMs = value;
  }

  get timers(): SignalTimer[] {
    return this.raw.timers;
  }

  set timers(value: SignalTimer[]) {
    this.raw.timers = value;
  }

  /**
   * Advances explicit timer state to `nowMs`, running every due callback in fire-time order (D5:
   * the caller injects time; the contract never reads a clock). Callbacks run without the state
   * lock held, so they may schedule or clear timers re-entrantly.
   */
  advances(nowMs: number): void {
    advanceSignalTimers(this.raw, nowMs);
  }

  clearTimeout(id: TimerId): void {
    clearSignalTimeout(this.raw, id);
  }

  setTimeout(delayMs: number, callback: () => void): TimerId {
    return setSignalTimeout(this.raw, delayMs, callback);
  }
}
