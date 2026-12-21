import type { InputIngressSource } from '@flighthq/host/contract';
import type {
  InputGamepadAxisData,
  InputGamepadButtonData,
  InputGamepadConnectData,
  InputKeyboardData,
  InputManager as InputManagerRaw,
  InputPointerData,
  InputTextData,
} from '@flighthq/input/contract';
import {
  createInputManager,
  detachGamepadInput,
  detachKeyboardInput,
  detachPointerInput,
  detachRelativePointerInput,
  detachTextInput,
  detachWheelInput,
  dispatchInputGamepadAxisMove,
  dispatchInputGamepadButtonDown,
  dispatchInputGamepadButtonUp,
  dispatchInputGamepadConnect,
  dispatchInputGamepadDisconnect,
  dispatchInputKeyDown,
  dispatchInputKeyUp,
  dispatchInputPointerCancel,
  dispatchInputPointerDown,
  dispatchInputPointerEnter,
  dispatchInputPointerLeave,
  dispatchInputPointerMove,
  dispatchInputPointerMoveRelative,
  dispatchInputPointerUp,
  dispatchInputTextEdit,
  dispatchInputTextInput,
  dispatchInputWheel,
} from '@flighthq/input/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class InputManager extends Entity {
  declare readonly raw: InputManagerRaw;

  constructor(raw: InputManagerRaw = createInputManager()) {
    super(raw);
  }

  /**
   * Allocates an input manager with every signal and `enabled` true (TS `createInputManager`).
   */
  static create(): InputManager {
    return new InputManager(createInputManager());
  }

  static override from(raw: InputManagerRaw): InputManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new InputManager(raw);
    if (wrapper instanceof InputManager) return wrapper;
    throw new TypeError('Cannot create InputManager: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get onGamepadAxisMove(): Signal<InputGamepadAxisData> {
    return this.raw.onGamepadAxisMove;
  }

  set onGamepadAxisMove(value: Signal<InputGamepadAxisData>) {
    this.raw.onGamepadAxisMove = value;
  }

  get onGamepadButtonDown(): Signal<InputGamepadButtonData> {
    return this.raw.onGamepadButtonDown;
  }

  set onGamepadButtonDown(value: Signal<InputGamepadButtonData>) {
    this.raw.onGamepadButtonDown = value;
  }

  get onGamepadButtonUp(): Signal<InputGamepadButtonData> {
    return this.raw.onGamepadButtonUp;
  }

  set onGamepadButtonUp(value: Signal<InputGamepadButtonData>) {
    this.raw.onGamepadButtonUp = value;
  }

  get onGamepadConnect(): Signal<InputGamepadConnectData> {
    return this.raw.onGamepadConnect;
  }

  set onGamepadConnect(value: Signal<InputGamepadConnectData>) {
    this.raw.onGamepadConnect = value;
  }

  get onGamepadDisconnect(): Signal<InputGamepadConnectData> {
    return this.raw.onGamepadDisconnect;
  }

  set onGamepadDisconnect(value: Signal<InputGamepadConnectData>) {
    this.raw.onGamepadDisconnect = value;
  }

  get onKeyDown(): Signal<InputKeyboardData> {
    return this.raw.onKeyDown;
  }

  set onKeyDown(value: Signal<InputKeyboardData>) {
    this.raw.onKeyDown = value;
  }

  get onKeyUp(): Signal<InputKeyboardData> {
    return this.raw.onKeyUp;
  }

  set onKeyUp(value: Signal<InputKeyboardData>) {
    this.raw.onKeyUp = value;
  }

  get onPointerCancel(): Signal<InputPointerData> {
    return this.raw.onPointerCancel;
  }

  set onPointerCancel(value: Signal<InputPointerData>) {
    this.raw.onPointerCancel = value;
  }

  get onPointerDown(): Signal<InputPointerData> {
    return this.raw.onPointerDown;
  }

  set onPointerDown(value: Signal<InputPointerData>) {
    this.raw.onPointerDown = value;
  }

  get onPointerEnter(): Signal<InputPointerData> {
    return this.raw.onPointerEnter;
  }

  set onPointerEnter(value: Signal<InputPointerData>) {
    this.raw.onPointerEnter = value;
  }

  get onPointerLeave(): Signal<InputPointerData> {
    return this.raw.onPointerLeave;
  }

  set onPointerLeave(value: Signal<InputPointerData>) {
    this.raw.onPointerLeave = value;
  }

  get onPointerMove(): Signal<InputPointerData> {
    return this.raw.onPointerMove;
  }

  set onPointerMove(value: Signal<InputPointerData>) {
    this.raw.onPointerMove = value;
  }

  get onPointerMoveRelative(): Signal<InputPointerData> {
    return this.raw.onPointerMoveRelative;
  }

  set onPointerMoveRelative(value: Signal<InputPointerData>) {
    this.raw.onPointerMoveRelative = value;
  }

  get onPointerUp(): Signal<InputPointerData> {
    return this.raw.onPointerUp;
  }

  set onPointerUp(value: Signal<InputPointerData>) {
    this.raw.onPointerUp = value;
  }

  get onTextEdit(): Signal<InputTextData> {
    return this.raw.onTextEdit;
  }

  set onTextEdit(value: Signal<InputTextData>) {
    this.raw.onTextEdit = value;
  }

  get onTextInput(): Signal<InputTextData> {
    return this.raw.onTextInput;
  }

  set onTextInput(value: Signal<InputTextData>) {
    this.raw.onTextInput = value;
  }

  get onWheel(): Signal<InputPointerData> {
    return this.raw.onWheel;
  }

  set onWheel(value: Signal<InputPointerData>) {
    this.raw.onWheel = value;
  }

  /**
   * Detaches gamepad ingress for exactly that manager/source binding (TS `detachGamepadInput`).
   */
  detachGamepad(source: Readonly<InputIngressSource>): void {
    detachGamepadInput(this.raw, source);
  }

  /**
   * Detaches keyboard ingress (TS `detachKeyboardInput`).
   */
  detachKeyboard(source: Readonly<InputIngressSource>): void {
    detachKeyboardInput(this.raw, source);
  }

  /**
   * Detaches pointer ingress (TS `detachPointerInput`).
   */
  detachPointer(source: Readonly<InputIngressSource>): void {
    detachPointerInput(this.raw, source);
  }

  /**
   * Detaches relative-pointer ingress (TS `detachRelativePointerInput`).
   */
  detachRelativePointer(source: Readonly<InputIngressSource>): void {
    detachRelativePointerInput(this.raw, source);
  }

  /**
   * Detaches text ingress (TS `detachTextInput`).
   */
  detachText(source: Readonly<InputIngressSource>): void {
    detachTextInput(this.raw, source);
  }

  /**
   * Detaches wheel ingress (TS `detachWheelInput`).
   */
  detachWheel(source: Readonly<InputIngressSource>): void {
    detachWheelInput(this.raw, source);
  }

  /**
   * Dispatches one normalized gamepad-axis event directly to `manager`, honoring its enabled flag.
   */
  dispatchGamepadAxisMove(data: Readonly<InputGamepadAxisData>): void {
    dispatchInputGamepadAxisMove(this.raw, data);
  }

  /**
   * Dispatches one normalized gamepad-button-down event directly to `manager`.
   */
  dispatchGamepadButtonDown(data: Readonly<InputGamepadButtonData>): void {
    dispatchInputGamepadButtonDown(this.raw, data);
  }

  /**
   * Dispatches one normalized gamepad-button-up event directly to `manager`.
   */
  dispatchGamepadButtonUp(data: Readonly<InputGamepadButtonData>): void {
    dispatchInputGamepadButtonUp(this.raw, data);
  }

  /**
   * Dispatches one normalized gamepad-connect event directly to `manager`.
   */
  dispatchGamepadConnect(data: Readonly<InputGamepadConnectData>): void {
    dispatchInputGamepadConnect(this.raw, data);
  }

  /**
   * Dispatches one normalized gamepad-disconnect event directly to `manager`.
   */
  dispatchGamepadDisconnect(data: Readonly<InputGamepadConnectData>): void {
    dispatchInputGamepadDisconnect(this.raw, data);
  }

  /**
   * Dispatches one normalized key-down event directly to `manager`.
   */
  dispatchKeyDown(data: Readonly<InputKeyboardData>): void {
    dispatchInputKeyDown(this.raw, data);
  }

  /**
   * Dispatches one normalized key-up event directly to `manager`.
   */
  dispatchKeyUp(data: Readonly<InputKeyboardData>): void {
    dispatchInputKeyUp(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-cancel event directly to `manager`.
   */
  dispatchPointerCancel(data: Readonly<InputPointerData>): void {
    dispatchInputPointerCancel(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-down event directly to `manager`.
   */
  dispatchPointerDown(data: Readonly<InputPointerData>): void {
    dispatchInputPointerDown(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-enter event directly to `manager`.
   */
  dispatchPointerEnter(data: Readonly<InputPointerData>): void {
    dispatchInputPointerEnter(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-leave event directly to `manager`.
   */
  dispatchPointerLeave(data: Readonly<InputPointerData>): void {
    dispatchInputPointerLeave(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-move event directly to `manager`.
   */
  dispatchPointerMove(data: Readonly<InputPointerData>): void {
    dispatchInputPointerMove(this.raw, data);
  }

  /**
   * Dispatches one normalized relative-pointer-move event directly to `manager`.
   */
  dispatchPointerMoveRelative(data: Readonly<InputPointerData>): void {
    dispatchInputPointerMoveRelative(this.raw, data);
  }

  /**
   * Dispatches one normalized pointer-up event directly to `manager`.
   */
  dispatchPointerUp(data: Readonly<InputPointerData>): void {
    dispatchInputPointerUp(this.raw, data);
  }

  /**
   * Dispatches one normalized in-progress text-edit event directly to `manager`.
   */
  dispatchTextEdit(data: Readonly<InputTextData>): void {
    dispatchInputTextEdit(this.raw, data);
  }

  /**
   * Dispatches one normalized committed text-input event directly to `manager`.
   */
  dispatchTextInput(data: Readonly<InputTextData>): void {
    dispatchInputTextInput(this.raw, data);
  }

  /**
   * Dispatches one normalized wheel event directly to `manager`.
   */
  dispatchWheel(data: Readonly<InputPointerData>): void {
    dispatchInputWheel(this.raw, data);
  }
}
