// Generated from crates/flight-input/src/input_signals.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import type { Signal } from '@flighthq/signals/contract';
import { createSignal } from '@flighthq/signals/contract';

import type {
  InputGamepadAxisData,
  InputGamepadButtonData,
  InputGamepadConnectData,
  InputKeyboardData,
  InputManager,
  InputPointerData,
  InputSignals,
  InputTextData,
} from './types.ts';
import { inputManagerRegistryStore } from './types.ts';

/**
 * Allocates an input manager with every signal and `enabled` true (TS `createInputManager`).
 */
export function createInputManager(): InputManager {
  let out: InputManager = Object.assign(allocateEntity<InputManager>(), {
    enabled: false,
    onGamepadAxisMove: allocateEntity<Signal<InputGamepadAxisData>>(),
    onGamepadButtonDown: allocateEntity<Signal<InputGamepadButtonData>>(),
    onGamepadButtonUp: allocateEntity<Signal<InputGamepadButtonData>>(),
    onGamepadConnect: allocateEntity<Signal<InputGamepadConnectData>>(),
    onGamepadDisconnect: allocateEntity<Signal<InputGamepadConnectData>>(),
    onKeyDown: allocateEntity<Signal<InputKeyboardData>>(),
    onKeyUp: allocateEntity<Signal<InputKeyboardData>>(),
    onPointerCancel: allocateEntity<Signal<InputPointerData>>(),
    onPointerDown: allocateEntity<Signal<InputPointerData>>(),
    onPointerEnter: allocateEntity<Signal<InputPointerData>>(),
    onPointerLeave: allocateEntity<Signal<InputPointerData>>(),
    onPointerMove: allocateEntity<Signal<InputPointerData>>(),
    onPointerMoveRelative: allocateEntity<Signal<InputPointerData>>(),
    onPointerUp: allocateEntity<Signal<InputPointerData>>(),
    onTextEdit: allocateEntity<Signal<InputTextData>>(),
    onTextInput: allocateEntity<Signal<InputTextData>>(),
    onWheel: allocateEntity<Signal<InputPointerData>>(),
  });
  initializeInputManager(out);
  return out;
}

/**
 * Allocates the full event signal group (TS `createInputSignals`).
 */
export function createInputSignals(): InputSignals {
  let out: InputSignals = Object.assign(allocateEntity<InputSignals>(), {
    onGamepadAxisMove: allocateEntity<Signal<InputGamepadAxisData>>(),
    onGamepadButtonDown: allocateEntity<Signal<InputGamepadButtonData>>(),
    onGamepadButtonUp: allocateEntity<Signal<InputGamepadButtonData>>(),
    onGamepadConnect: allocateEntity<Signal<InputGamepadConnectData>>(),
    onGamepadDisconnect: allocateEntity<Signal<InputGamepadConnectData>>(),
    onKeyDown: allocateEntity<Signal<InputKeyboardData>>(),
    onKeyUp: allocateEntity<Signal<InputKeyboardData>>(),
    onPointerCancel: allocateEntity<Signal<InputPointerData>>(),
    onPointerDown: allocateEntity<Signal<InputPointerData>>(),
    onPointerEnter: allocateEntity<Signal<InputPointerData>>(),
    onPointerLeave: allocateEntity<Signal<InputPointerData>>(),
    onPointerMove: allocateEntity<Signal<InputPointerData>>(),
    onPointerMoveRelative: allocateEntity<Signal<InputPointerData>>(),
    onPointerUp: allocateEntity<Signal<InputPointerData>>(),
    onTextEdit: allocateEntity<Signal<InputTextData>>(),
    onTextInput: allocateEntity<Signal<InputTextData>>(),
    onWheel: allocateEntity<Signal<InputPointerData>>(),
  });
  initializeInputSignals(out);
  return out;
}

/**
 * Gives a manager under construction its enabled flag and signals (TS `initializeInputManager`).
 */
export function initializeInputManager(out: InputManager): void {
  const signals = createInputSignals();
  const borrowed = signals;
  out.enabled = true;
  out.onGamepadAxisMove = borrowed.onGamepadAxisMove;
  out.onGamepadButtonDown = borrowed.onGamepadButtonDown;
  out.onGamepadButtonUp = borrowed.onGamepadButtonUp;
  out.onGamepadConnect = borrowed.onGamepadConnect;
  out.onGamepadDisconnect = borrowed.onGamepadDisconnect;
  out.onKeyDown = borrowed.onKeyDown;
  out.onKeyUp = borrowed.onKeyUp;
  out.onPointerCancel = borrowed.onPointerCancel;
  out.onPointerDown = borrowed.onPointerDown;
  out.onPointerEnter = borrowed.onPointerEnter;
  out.onPointerLeave = borrowed.onPointerLeave;
  out.onPointerMove = borrowed.onPointerMove;
  out.onPointerMoveRelative = borrowed.onPointerMoveRelative;
  out.onPointerUp = borrowed.onPointerUp;
  out.onTextEdit = borrowed.onTextEdit;
  out.onTextInput = borrowed.onTextInput;
  out.onWheel = borrowed.onWheel;
  inputManagerRegistryStore.set(out, { sink: undefined, bindings: [] });
}

/**
 * Gives a signal group under construction all 16 inert signals (TS `initializeInputSignals`).
 */
export function initializeInputSignals(out: InputSignals): void {
  out.onGamepadAxisMove = createSignal();
  out.onGamepadButtonDown = createSignal();
  out.onGamepadButtonUp = createSignal();
  out.onGamepadConnect = createSignal();
  out.onGamepadDisconnect = createSignal();
  out.onKeyDown = createSignal();
  out.onKeyUp = createSignal();
  out.onPointerCancel = createSignal();
  out.onPointerDown = createSignal();
  out.onPointerEnter = createSignal();
  out.onPointerLeave = createSignal();
  out.onPointerMove = createSignal();
  out.onPointerMoveRelative = createSignal();
  out.onPointerUp = createSignal();
  out.onTextEdit = createSignal();
  out.onTextInput = createSignal();
  out.onWheel = createSignal();
}
