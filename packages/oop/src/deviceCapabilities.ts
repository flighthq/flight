import type { DeviceCapabilities as DeviceCapabilitiesRaw, HostDeviceCapability } from '@flighthq/device/contract';
import { createDeviceCapabilities, getDeviceCapabilities } from '@flighthq/device/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class DeviceCapabilities extends Entity {
  declare readonly raw: DeviceCapabilitiesRaw;

  constructor(raw: DeviceCapabilitiesRaw = createDeviceCapabilities()) {
    super(raw);
  }

  static create(): DeviceCapabilities {
    return new DeviceCapabilities(createDeviceCapabilities());
  }

  static override from(raw: DeviceCapabilitiesRaw): DeviceCapabilities {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DeviceCapabilities(raw);
    if (wrapper instanceof DeviceCapabilities) return wrapper;
    throw new TypeError('Cannot create DeviceCapabilities: the entity already has a different wrapper');
  }

  get hasKeyboard(): boolean {
    return this.raw.hasKeyboard;
  }

  set hasKeyboard(value: boolean) {
    this.raw.hasKeyboard = value;
  }

  get hasMouse(): boolean {
    return this.raw.hasMouse;
  }

  set hasMouse(value: boolean) {
    this.raw.hasMouse = value;
  }

  get hasStylus(): boolean {
    return this.raw.hasStylus;
  }

  set hasStylus(value: boolean) {
    this.raw.hasStylus = value;
  }

  get(hostDevice: Readonly<HostDeviceCapability>): void {
    getDeviceCapabilities(hostDevice, this.raw);
  }
}
