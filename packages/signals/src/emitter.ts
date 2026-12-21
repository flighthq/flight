// Hand-maintained: crates/flight-signals/src/emitter.rs is target-native, because its teardown follows Rust
// lock and ownership rules JavaScript does not have. Keep the observable behavior in step with it.

import { compactSignalData } from './slot.ts';
import type { SignalData, Signal, SignalSlot } from './types.ts';

function beginSignalDispatch<T>(data: SignalData<T> | undefined): boolean {
  let state = data!;
  const signalData = state;
  if (signalData === undefined) {
    return false;
  }
  signalData.cancelled = false;
  signalData.depth += 1;
  return true;
}

export function cancelSignal<T>(signal: Signal<T>): void {
  let state = signal.data!;
  if (state !== undefined) {
    const signalData = state;
    signalData.cancelled = true;
  }
}

/**
 * Emits the signal in priority order. The data lock is held only to read or update one entry at
 * a time, never across a callback, so a slot may re-entrantly connect, disconnect, emit or
 * cancel (D4). Slots added ahead of the cursor during the walk are reached, as in TS.
 */
function dispatchSignalData<T>(signal: Signal<T>, args: T): boolean {
  if (!beginSignalDispatch(signal.data)) {
    return false;
  }
  let index = 0;
  while (signalDispatchHasIndex(signal.data, index)) {
    const slot = takeSignalDispatchSlot(signal.data, index);
    if (slot !== undefined) {
      const callback = slot;
      callback(args);
      const cancelled = signalDataCancelled(signal.data);
      if (cancelled) {
        break;
      }
    }
    index += 1;
  }
  if (endSignalDispatch(signal.data)) {
    return compactSignalData(signal.data);
  }
  return false;
}

/**
 * Calls the source-required emitter, including custom callbacks and spread wrappers.
 */
export function emitSignal<T>(signal: Signal<T>, args: T): void {
  const emit = signal.emit!;
  emit(args);
}

function endSignalDispatch<T>(data: SignalData<T> | undefined): boolean {
  let state = data!;
  const signalData = state;
  if (signalData === undefined) {
    return false;
  }
  signalData.depth -= 1;
  return signalData.depth === 0;
}

// The slot to call at `index`. A once slot is tombstoned here, so it is consumed before it runs: a
// re-entrant emission cannot invoke it again, and a cancelling callback still consumes it.
function takeSignalDispatchSlot<T>(data: SignalData<T> | undefined, index: number): SignalSlot<T> | undefined {
  const state = data!;
  const signalData = state;
  if (signalData === undefined) {
    return undefined;
  }
  if (index >= signalData.slots.length || signalData.paused[index]) {
    return undefined;
  }
  const slot = signalData.slots[index];
  if (!signalData.repeat[index]) {
    signalData.slots[index] = undefined;
  }
  return slot;
}

function signalDataCancelled<T>(data: SignalData<T> | undefined): boolean {
  const state = data!;
  const signalData = state;
  if (signalData === undefined) {
    return false;
  }
  return signalData.cancelled;
}

function signalDispatchHasIndex<T>(data: SignalData<T> | undefined, index: number): boolean {
  const state = data!;
  const signalData = state;
  if (signalData === undefined) {
    return false;
  }
  return index < signalData.slots.length;
}

export { dispatchSignalData, signalDataCancelled };
