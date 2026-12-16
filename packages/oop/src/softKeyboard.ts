import type {
  HostSoftKeyboardChangeCapability,
  HostSoftKeyboardInfoCapability,
  SoftKeyboard as SoftKeyboardRaw,
  SoftKeyboardAttachResult,
} from '@flighthq/keyboard/contract';
import {
  attachSoftKeyboard,
  createSoftKeyboard,
  detachSoftKeyboard,
  disposeSoftKeyboard,
} from '@flighthq/keyboard/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SoftKeyboard extends Entity {
  declare readonly raw: SoftKeyboardRaw;

  constructor(raw: SoftKeyboardRaw = createSoftKeyboard()) {
    super(raw);
  }

  static create(): SoftKeyboard {
    return new SoftKeyboard(createSoftKeyboard());
  }

  static override from(raw: SoftKeyboardRaw): SoftKeyboard {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SoftKeyboard(raw);
    if (wrapper instanceof SoftKeyboard) return wrapper;
    throw new TypeError('Cannot create SoftKeyboard: the entity already has a different wrapper');
  }

  get onHide(): Signal<void> {
    return this.raw.onHide;
  }

  set onHide(value: Signal<void>) {
    this.raw.onHide = value;
  }

  get onResize(): Signal<number> {
    return this.raw.onResize;
  }

  set onResize(value: Signal<number>) {
    this.raw.onResize = value;
  }

  get onShow(): Signal<number> {
    return this.raw.onShow;
  }

  set onShow(value: Signal<number>) {
    this.raw.onShow = value;
  }

  attach(
    hostSoftKeyboardChange: Readonly<HostSoftKeyboardChangeCapability>,
    hostSoftKeyboardInfo: Readonly<HostSoftKeyboardInfoCapability>,
  ): Promise<SoftKeyboardAttachResult> {
    return attachSoftKeyboard(hostSoftKeyboardChange, hostSoftKeyboardInfo, this.raw);
  }

  detach(): void {
    detachSoftKeyboard(this.raw);
  }

  dispose(): void {
    disposeSoftKeyboard(this.raw);
  }
}
