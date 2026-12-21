// Generated from crates/flight-input/src/input_binding.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { InputIngressSource } from '@flighthq/host/contract';
import { emitSignal } from '@flighthq/signals/contract';

import type {
  AttachInputOptions,
  GamepadRumbleOptions,
  HostInputCursorPositionCapability,
  HostInputGamepadRumbleCapability,
  HostInputIngressCapability,
  HostInputTextInputCapability,
  InputGamepadAxisData,
  InputGamepadButtonData,
  InputGamepadConnectData,
  InputIngressRelease,
  InputIngressSink,
  InputKeyboardData,
  InputManager,
  InputPointerData,
  InputTextCandidateRectangle,
  InputTextData,
} from './types.ts';
import { inputManagerRegistryStore } from './types.ts';

enum InputBindingKind {
  Gamepad = 'gamepad',
  Keyboard = 'keyboard',
  Pointer = 'pointer',
  RelativePointer = 'relativePointer',
  Text = 'text',
  Wheel = 'wheel',
}

interface InputBinding {
  source: InputIngressSource;
  kind: InputBindingKind;
  release: InputIngressRelease;
}

interface InputManagerRuntime {
  sink?: InputIngressSink;
  bindings: InputBinding[];
}

/**
 * Attaches gamepad ingress (TS `attachGamepadInput`). The release is origin-pinned per manager,
 * source identity and input kind.
 */
export function attachGamepadInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachGamepad(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.Gamepad, release);
}

/**
 * Attaches keyboard ingress (TS `attachKeyboardInput`).
 */
export function attachKeyboardInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachKeyboard(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.Keyboard, release);
}

/**
 * Attaches pointer ingress (TS `attachPointerInput`).
 */
export function attachPointerInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachPointer(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.Pointer, release);
}

/**
 * Attaches relative-pointer ingress (TS `attachRelativePointerInput`).
 */
export function attachRelativePointerInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachRelativePointer(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.RelativePointer, release);
}

/**
 * Attaches text ingress (TS `attachTextInput`).
 */
export function attachTextInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachText(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.Text, release);
}

/**
 * Attaches wheel ingress (TS `attachWheelInput`).
 */
export function attachWheelInput(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  options?: Readonly<AttachInputOptions>,
): void {
  const sink = getOrCreateSink(manager);
  const release = hostInputIngress.attachWheel(source, sink, options);
  setInputBinding(manager, source, InputBindingKind.Wheel, release);
}

function buildInputIngressSink(manager: InputManager): InputIngressSink {
  const captured = manager;
  let gamepadAxisMove: (arg0: Readonly<InputGamepadAxisData>) => void;
  {
    const manager_1 = captured;
    gamepadAxisMove = (data: Readonly<InputGamepadAxisData>) => {
      return dispatchInputGamepadAxisMove(manager_1, data);
    };
  }
  let gamepadButtonDown: (arg0: Readonly<InputGamepadButtonData>) => void;
  {
    const manager_1 = captured;
    gamepadButtonDown = (data: Readonly<InputGamepadButtonData>) => {
      return dispatchInputGamepadButtonDown(manager_1, data);
    };
  }
  let gamepadButtonUp: (arg0: Readonly<InputGamepadButtonData>) => void;
  {
    const manager_1 = captured;
    gamepadButtonUp = (data: Readonly<InputGamepadButtonData>) => {
      return dispatchInputGamepadButtonUp(manager_1, data);
    };
  }
  let gamepadConnect: (arg0: Readonly<InputGamepadConnectData>) => void;
  {
    const manager_1 = captured;
    gamepadConnect = (data: Readonly<InputGamepadConnectData>) => {
      return dispatchInputGamepadConnect(manager_1, data);
    };
  }
  let gamepadDisconnect: (arg0: Readonly<InputGamepadConnectData>) => void;
  {
    const manager_1 = captured;
    gamepadDisconnect = (data: Readonly<InputGamepadConnectData>) => {
      return dispatchInputGamepadDisconnect(manager_1, data);
    };
  }
  let keyDown: (arg0: Readonly<InputKeyboardData>) => void;
  {
    const manager_1 = captured;
    keyDown = (data: Readonly<InputKeyboardData>) => dispatchInputKeyDown(manager_1, data);
  }
  let keyUp: (arg0: Readonly<InputKeyboardData>) => void;
  {
    const manager_1 = captured;
    keyUp = (data: Readonly<InputKeyboardData>) => dispatchInputKeyUp(manager_1, data);
  }
  let pointerCancel: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerCancel = (data: Readonly<InputPointerData>) => dispatchInputPointerCancel(manager_1, data);
  }
  let pointerDown: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerDown = (data: Readonly<InputPointerData>) => dispatchInputPointerDown(manager_1, data);
  }
  let pointerEnter: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerEnter = (data: Readonly<InputPointerData>) => dispatchInputPointerEnter(manager_1, data);
  }
  let pointerLeave: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerLeave = (data: Readonly<InputPointerData>) => dispatchInputPointerLeave(manager_1, data);
  }
  let pointerMove: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerMove = (data: Readonly<InputPointerData>) => dispatchInputPointerMove(manager_1, data);
  }
  let pointerMoveRelative: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerMoveRelative = (data: Readonly<InputPointerData>) => {
      return dispatchInputPointerMoveRelative(manager_1, data);
    };
  }
  let pointerUp: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    pointerUp = (data: Readonly<InputPointerData>) => dispatchInputPointerUp(manager_1, data);
  }
  let textEdit: (arg0: Readonly<InputTextData>) => void;
  {
    const manager_1 = captured;
    textEdit = (data: Readonly<InputTextData>) => dispatchInputTextEdit(manager_1, data);
  }
  let textInput: (arg0: Readonly<InputTextData>) => void;
  {
    const manager_1 = captured;
    textInput = (data: Readonly<InputTextData>) => dispatchInputTextInput(manager_1, data);
  }
  let wheel: (arg0: Readonly<InputPointerData>) => void;
  {
    const manager_1 = captured;
    wheel = (data: Readonly<InputPointerData>) => dispatchInputWheel(manager_1, data);
  }
  let isEnabled: () => boolean;
  {
    const manager_1 = captured;
    isEnabled = () => isManagerEnabled(manager_1);
  }
  return {
    gamepadAxisMove,
    gamepadButtonDown,
    gamepadButtonUp,
    gamepadConnect,
    gamepadDisconnect,
    isEnabled,
    keyDown,
    keyUp,
    pointerCancel,
    pointerDown,
    pointerEnter,
    pointerLeave,
    pointerMove,
    pointerMoveRelative,
    pointerUp,
    textEdit,
    textInput,
    wheel,
  };
}

function clearInputBinding(manager: InputManager, source: Readonly<InputIngressSource>, kind: InputBindingKind): void {
  {
    const release = takeInputBindingRelease(manager, source, kind);
    if (release !== undefined) {
      release();
    }
  }
}

/**
 * Detaches gamepad ingress for exactly that manager/source binding (TS `detachGamepadInput`).
 */
export function detachGamepadInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.Gamepad);
}

/**
 * Detaches keyboard ingress (TS `detachKeyboardInput`).
 */
export function detachKeyboardInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.Keyboard);
}

/**
 * Detaches pointer ingress (TS `detachPointerInput`).
 */
export function detachPointerInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.Pointer);
}

/**
 * Detaches relative-pointer ingress (TS `detachRelativePointerInput`).
 */
export function detachRelativePointerInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.RelativePointer);
}

/**
 * Detaches text ingress (TS `detachTextInput`).
 */
export function detachTextInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.Text);
}

/**
 * Detaches wheel ingress (TS `detachWheelInput`).
 */
export function detachWheelInput(manager: InputManager, source: Readonly<InputIngressSource>): void {
  clearInputBinding(manager, source, InputBindingKind.Wheel);
}

/**
 * Dispatches one normalized gamepad-axis event directly to `manager`, honoring its enabled flag.
 */
export function dispatchInputGamepadAxisMove(manager: InputManager, data: Readonly<InputGamepadAxisData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onGamepadAxisMove;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized gamepad-button-down event directly to `manager`.
 */
export function dispatchInputGamepadButtonDown(manager: InputManager, data: Readonly<InputGamepadButtonData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onGamepadButtonDown;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized gamepad-button-up event directly to `manager`.
 */
export function dispatchInputGamepadButtonUp(manager: InputManager, data: Readonly<InputGamepadButtonData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onGamepadButtonUp;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized gamepad-connect event directly to `manager`.
 */
export function dispatchInputGamepadConnect(manager: InputManager, data: Readonly<InputGamepadConnectData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onGamepadConnect;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized gamepad-disconnect event directly to `manager`.
 */
export function dispatchInputGamepadDisconnect(manager: InputManager, data: Readonly<InputGamepadConnectData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onGamepadDisconnect;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized key-down event directly to `manager`.
 */
export function dispatchInputKeyDown(manager: InputManager, data: Readonly<InputKeyboardData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onKeyDown;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized key-up event directly to `manager`.
 */
export function dispatchInputKeyUp(manager: InputManager, data: Readonly<InputKeyboardData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onKeyUp;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-cancel event directly to `manager`.
 */
export function dispatchInputPointerCancel(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerCancel;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-down event directly to `manager`.
 */
export function dispatchInputPointerDown(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerDown;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-enter event directly to `manager`.
 */
export function dispatchInputPointerEnter(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerEnter;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-leave event directly to `manager`.
 */
export function dispatchInputPointerLeave(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerLeave;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-move event directly to `manager`.
 */
export function dispatchInputPointerMove(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerMove;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized relative-pointer-move event directly to `manager`.
 */
export function dispatchInputPointerMoveRelative(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerMoveRelative;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized pointer-up event directly to `manager`.
 */
export function dispatchInputPointerUp(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onPointerUp;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized in-progress text-edit event directly to `manager`.
 */
export function dispatchInputTextEdit(manager: InputManager, data: Readonly<InputTextData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onTextEdit;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized committed text-input event directly to `manager`.
 */
export function dispatchInputTextInput(manager: InputManager, data: Readonly<InputTextData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onTextInput;
  emitSignal(signal, data);
}

/**
 * Dispatches one normalized wheel event directly to `manager`.
 */
export function dispatchInputWheel(manager: InputManager, data: Readonly<InputPointerData>): void {
  if (!isManagerEnabled(manager)) {
    return;
  }
  const signal = manager.onWheel;
  emitSignal(signal, data);
}

function getInputManagerRegistry(manager: InputManager): InputManagerRuntime {
  return inputManagerRegistryStore.get(manager)!;
}

function getOrCreateSink(manager: InputManager): InputIngressSink {
  const candidate = buildInputIngressSink(manager);
  let locked = manager;
  const registry = getInputManagerRegistry(locked);
  if (registry.sink !== undefined) {
    const sink = registry.sink;
    return sink;
  }
  registry.sink = candidate;
  return candidate;
}

function isInputBindingFor(
  binding: Readonly<InputBinding>,
  source: Readonly<InputIngressSource>,
  kind: InputBindingKind,
): boolean {
  return binding.kind === kind && binding.source.handle === source.handle;
}

function isManagerEnabled(manager: InputManager): boolean {
  return manager.enabled;
}

function setInputBinding(
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  kind: InputBindingKind,
  release: InputIngressRelease,
): void {
  {
    const previous = takeInputBindingRelease(manager, source, kind);
    if (previous !== undefined) {
      previous();
    }
  }
  let locked = manager;
  const registry = getInputManagerRegistry(locked);
  registry.bindings.push({ source, kind, release });
}

/**
 * Starts rumble on one gamepad through the host's rumble capability (TS `playInputGamepadRumble`).
 * Returns false when the host cannot rumble that gamepad, such as one that has disconnected.
 */
export function playInputGamepadRumble(
  hostInputGamepadRumble: Readonly<HostInputGamepadRumbleCapability>,
  gamepad: number,
  options: Readonly<GamepadRumbleOptions>,
): boolean {
  return hostInputGamepadRumble.play(gamepad, options);
}

/**
 * Stops rumble on one gamepad through the host's rumble capability (TS `resetInputGamepadRumble`).
 * Returns false when the host cannot rumble that gamepad.
 */
export function resetInputGamepadRumble(
  hostInputGamepadRumble: Readonly<HostInputGamepadRumbleCapability>,
  gamepad: number,
): boolean {
  return hostInputGamepadRumble.reset(gamepad);
}

/**
 * Moves the system cursor to `x`, `y` in logical pixels relative to the content area of the
 * window `source` belongs to. Returns `false` when the host cannot move the cursor now.
 */
export function setInputCursorPosition(
  hostInputCursorPosition: Readonly<HostInputCursorPositionCapability>,
  source: Readonly<InputIngressSource>,
  x: number,
  y: number,
): boolean {
  return hostInputCursorPosition.setPosition(source, x, y);
}

/**
 * Sets the logical-coordinate area that the native text-input candidate window should avoid.
 */
export function setInputTextCandidateRectangle(
  hostInputTextInput: Readonly<HostInputTextInputCapability>,
  source: Readonly<InputIngressSource>,
  rectangle: Readonly<InputTextCandidateRectangle>,
): boolean {
  return hostInputTextInput.setCandidateRectangle(source, rectangle);
}

function takeInputBindingRelease(
  manager: InputManager,
  source: Readonly<InputIngressSource>,
  kind: InputBindingKind,
): InputIngressRelease | undefined {
  let locked = manager;
  const registry = getInputManagerRegistry(locked);
  let release = undefined;
  for (const binding of registry.bindings) {
    if (isInputBindingFor(binding, source, kind)) {
      release = binding.release;
      break;
    }
  }
  {
    const keep: (item: (typeof registry.bindings)[number]) => boolean = (binding) => {
      return !isInputBindingFor(binding, source, kind);
    };
    let kept = 0;
    let retainIndex = 0;
    try {
      for (; retainIndex < registry.bindings.length; retainIndex++) {
        const item = registry.bindings[retainIndex];
        if (keep(item)) {
          registry.bindings[kept] = item;
          kept++;
        }
      }
    } finally {
      const retainLength = registry.bindings.length;
      for (let rest = retainIndex; rest < retainLength; rest++) {
        registry.bindings[kept + rest - retainIndex] = registry.bindings[rest];
      }
      registry.bindings.length = kept + retainLength - retainIndex;
    }
  }
  return release;
}

export type { InputManagerRuntime };
