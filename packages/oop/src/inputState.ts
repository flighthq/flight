import type {
  InputDisposer,
  InputManager as InputManagerRaw,
  InputState as InputStateRaw,
} from '@flighthq/input/contract';
import {
  connectInputStateToInputManager,
  createInputState,
  endInputStateFrame,
  getInputGamepadAxis,
  isInputGamepadButtonDown,
  isInputKeyDown,
  isInputPointerButtonDown,
  wasInputGamepadButtonPressed,
  wasInputGamepadButtonReleased,
  wasInputKeyPressed,
  wasInputKeyReleased,
} from '@flighthq/input/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { InputManager } from './inputManager.ts';

export class InputState extends Entity {
  declare readonly raw: InputStateRaw;

  constructor(raw: InputStateRaw = createInputState()) {
    super(raw);
  }

  /**
   * Allocates an empty held-state snapshot (TS `createInputState`).
   */
  static create(): InputState {
    return new InputState(createInputState());
  }

  static override from(raw: InputStateRaw): InputState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new InputState(raw);
    if (wrapper instanceof InputState) return wrapper;
    throw new TypeError('Cannot create InputState: the entity already has a different wrapper');
  }

  get axisValues(): Map<number, number> {
    return this.raw.axisValues;
  }

  set axisValues(value: Map<number, number>) {
    this.raw.axisValues = value;
  }

  get gamepadButtonsDown(): Set<number> {
    return this.raw.gamepadButtonsDown;
  }

  set gamepadButtonsDown(value: Set<number>) {
    this.raw.gamepadButtonsDown = value;
  }

  get justPressedGamepadButtons(): Set<number> {
    return this.raw.justPressedGamepadButtons;
  }

  set justPressedGamepadButtons(value: Set<number>) {
    this.raw.justPressedGamepadButtons = value;
  }

  get justPressedKeys(): Set<number> {
    return this.raw.justPressedKeys;
  }

  set justPressedKeys(value: Set<number>) {
    this.raw.justPressedKeys = value;
  }

  get justReleasedGamepadButtons(): Set<number> {
    return this.raw.justReleasedGamepadButtons;
  }

  set justReleasedGamepadButtons(value: Set<number>) {
    this.raw.justReleasedGamepadButtons = value;
  }

  get justReleasedKeys(): Set<number> {
    return this.raw.justReleasedKeys;
  }

  set justReleasedKeys(value: Set<number>) {
    this.raw.justReleasedKeys = value;
  }

  get keysDown(): Set<number> {
    return this.raw.keysDown;
  }

  set keysDown(value: Set<number>) {
    this.raw.keysDown = value;
  }

  get pointerButtonsDown(): Map<number, number> {
    return this.raw.pointerButtonsDown;
  }

  set pointerButtonsDown(value: Map<number, number>) {
    this.raw.pointerButtonsDown = value;
  }

  /**
   * Subscribes a state to every manager signal and returns a disposer (TS
   * `connectInputStateToInputManager`). Edge sets record transitions, so a held key's auto-repeat
   * does not count as a new press and a press plus release in one frame both survive.
   */
  connectToInputManager(manager: InputManager | InputManagerRaw): InputDisposer {
    return connectInputStateToInputManager(this.raw, manager instanceof Entity ? manager.raw : manager);
  }

  /**
   * Clears the four per-frame edge sets (TS `endInputStateFrame`).
   */
  endFrame(): void {
    endInputStateFrame(this.raw);
  }

  /**
   * Returns the current gamepad axis value, or 0 when not recorded (TS `getInputGamepadAxis`).
   */
  getGamepadAxis(gamepad: number, axis: number): number {
    return getInputGamepadAxis(this.raw, gamepad, axis);
  }

  /**
   * Returns whether the gamepad button is held (TS `isInputGamepadButtonDown`).
   */
  isGamepadButtonDown(gamepad: number, button: number): boolean {
    return isInputGamepadButtonDown(this.raw, gamepad, button);
  }

  /**
   * Returns whether the key code is held (TS `isInputKeyDown`).
   */
  isKeyDown(keyCode: number): boolean {
    return isInputKeyDown(this.raw, keyCode);
  }

  /**
   * Returns whether the pointer button is held for that pointer (TS `isInputPointerButtonDown`).
   */
  isPointerButtonDown(pointerId: number, button: number): boolean {
    return isInputPointerButtonDown(this.raw, pointerId, button);
  }

  /**
   * Returns whether the gamepad button transitioned up -> down this frame (TS
   * `wasInputGamepadButtonPressed`).
   */
  wasGamepadButtonPressed(gamepad: number, button: number): boolean {
    return wasInputGamepadButtonPressed(this.raw, gamepad, button);
  }

  /**
   * Returns whether the gamepad button transitioned down -> up this frame (TS
   * `wasInputGamepadButtonReleased`).
   */
  wasGamepadButtonReleased(gamepad: number, button: number): boolean {
    return wasInputGamepadButtonReleased(this.raw, gamepad, button);
  }

  /**
   * Returns whether the key transitioned up -> down this frame (TS `wasInputKeyPressed`).
   */
  wasKeyPressed(keyCode: number): boolean {
    return wasInputKeyPressed(this.raw, keyCode);
  }

  /**
   * Returns whether the key transitioned down -> up this frame (TS `wasInputKeyReleased`).
   */
  wasKeyReleased(keyCode: number): boolean {
    return wasInputKeyReleased(this.raw, keyCode);
  }
}
