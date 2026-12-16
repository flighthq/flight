// Hand-maintained: crates/flight-signals/src/signal.rs is target-native, because its teardown follows Rust
// lock and ownership rules JavaScript does not have. Keep the observable behavior in step with it.

import { allocateEntity } from '@flighthq/entity/contract';

import { dispatchSignalData } from './emitter.ts';
import type { Signal } from './types.ts';

export function createSignal<T>(): Signal<T> {
  let out: Signal<T> = allocateEntity<Signal<T>>();
  out.emit = (_unused0: T) => {};
  out.data = undefined;
  initializeSignal(out);
  return out;
}

export function initializeSignal<T>(out: Signal<T>): void {
  out.data = undefined;
  installDefaultSignalEmitter(out);
}

/**
 * Restores native D4 dispatch without holding an emitter-cell lock during callbacks.
 */
function installDefaultSignalEmitter<T>(signal: Signal<T>): void {
  const dispatchSignal = Object.defineProperties(
    { ...signal },
    {
      data: {
        get: () => signal.data,
        set: (value) => {
          signal.data = value;
        },
        enumerable: true,
        configurable: true,
      },
    },
  );
  signal.emit = (args) => {
    if (dispatchSignalData(dispatchSignal, args)) {
      dispatchSignal.data = undefined;
      signal.emit = (_unused0) => {};
    }
  };
}

export { installDefaultSignalEmitter };
