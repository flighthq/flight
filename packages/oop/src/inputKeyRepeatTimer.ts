import type {
  InputKeyRepeatOptions,
  InputKeyRepeatTimer as InputKeyRepeatTimerRaw,
  InputRepeatCallback,
} from '@flighthq/input/contract';
import {
  advanceInputKeyRepeatTimer,
  createInputKeyRepeatTimer,
  startInputKeyRepeatTimer,
  stopInputKeyRepeatTimer,
} from '@flighthq/input/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class InputKeyRepeatTimer extends Entity {
  declare readonly raw: InputKeyRepeatTimerRaw;

  constructor(raw: InputKeyRepeatTimerRaw) {
    super(raw);
  }

  /**
   * Allocates a reusable key-repeat timer from the supplied timings (TS
   * `createInputKeyRepeatTimer`). Timing is caller-driven; no real timer is created.
   */
  static create(options: Readonly<InputKeyRepeatOptions>): InputKeyRepeatTimer {
    return new InputKeyRepeatTimer(createInputKeyRepeatTimer(options));
  }

  static override from(raw: InputKeyRepeatTimerRaw): InputKeyRepeatTimer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new InputKeyRepeatTimer(raw);
    if (wrapper instanceof InputKeyRepeatTimer) return wrapper;
    throw new TypeError('Cannot create InputKeyRepeatTimer: the entity already has a different wrapper');
  }

  /**
   * Drives the timer against the caller's clock (explicit-clock replacement for the source's real
   * timers). Fires every due tick in order: the delayed tick, then one tick per elapsed interval.
   */
  advance(nowMs: number): void {
    advanceInputKeyRepeatTimer(this.raw, nowMs);
  }

  /**
   * Starts the repeat cycle at the caller's clock: invokes the callback immediately, then schedules
   * the delayed tick and the interval ticks (TS `InputKeyRepeatTimer.start`).
   */
  start(callback: InputRepeatCallback, nowMs: number): void {
    startInputKeyRepeatTimer(this.raw, callback, nowMs);
  }

  /**
   * Cancels the repeat cycle and drops its callback (TS `InputKeyRepeatTimer.stop`).
   */
  stop(): void {
    stopInputKeyRepeatTimer(this.raw);
  }
}
