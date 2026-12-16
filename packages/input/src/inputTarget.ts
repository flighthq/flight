// Generated from crates/flight-input/src/input_target.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';

import type { InputTargetHandle } from './types.ts';

/**
 * Allocates an input target handle for a host adapter (TS `InputTargetHandle` is an Entity but the
 * pinned TS package exports no factory).
 */
export function createInputTargetHandle(): InputTargetHandle {
  let out: InputTargetHandle = allocateEntity<InputTargetHandle>();
  initializeInputTargetHandle(out);
  return out;
}

/**
 * Re-initializes an input target handle under construction (D12).
 */
export function initializeInputTargetHandle(_out: InputTargetHandle): void {}
