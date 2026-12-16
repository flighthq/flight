import type { HostDeviceCapability, SafeAreaInsets as SafeAreaInsetsRaw } from '@flighthq/device/contract';
import { createSafeAreaInsets, getSafeAreaInsets } from '@flighthq/device/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SafeAreaInsets extends Entity {
  declare readonly raw: SafeAreaInsetsRaw;

  constructor(raw: SafeAreaInsetsRaw = createSafeAreaInsets()) {
    super(raw);
  }

  static create(): SafeAreaInsets {
    return new SafeAreaInsets(createSafeAreaInsets());
  }

  static override from(raw: SafeAreaInsetsRaw): SafeAreaInsets {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SafeAreaInsets(raw);
    if (wrapper instanceof SafeAreaInsets) return wrapper;
    throw new TypeError('Cannot create SafeAreaInsets: the entity already has a different wrapper');
  }

  get bottom(): number {
    return this.raw.bottom;
  }

  set bottom(value: number) {
    this.raw.bottom = value;
  }

  get left(): number {
    return this.raw.left;
  }

  set left(value: number) {
    this.raw.left = value;
  }

  get right(): number {
    return this.raw.right;
  }

  set right(value: number) {
    this.raw.right = value;
  }

  get top(): number {
    return this.raw.top;
  }

  set top(value: number) {
    this.raw.top = value;
  }

  get(hostDevice: Readonly<HostDeviceCapability>): void {
    getSafeAreaInsets(hostDevice, this.raw);
  }
}
