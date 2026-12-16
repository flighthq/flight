import type {
  WgpuDevice as WgpuDeviceRaw,
  WgpuDeviceState as WgpuDeviceStateRaw,
} from '@flighthq/render-wgpu/contract';
import { createWgpuDeviceState } from '@flighthq/render-wgpu/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { WgpuDevice } from './wgpuDevice.ts';

export class WgpuDeviceState extends Entity {
  declare readonly raw: WgpuDeviceStateRaw;

  constructor(raw: WgpuDeviceStateRaw) {
    super(raw);
  }

  static create(device: WgpuDevice | WgpuDeviceRaw): WgpuDeviceState {
    return new WgpuDeviceState(createWgpuDeviceState(device instanceof Entity ? device.raw : device));
  }

  static override from(raw: WgpuDeviceStateRaw): WgpuDeviceState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuDeviceState(raw);
    if (wrapper instanceof WgpuDeviceState) return wrapper;
    throw new TypeError('Cannot create WgpuDeviceState: the entity already has a different wrapper');
  }

  get device(): WgpuDevice {
    const raw = this.raw.device;
    return WgpuDevice.from(raw);
  }

  set device(value: WgpuDevice | WgpuDeviceRaw) {
    this.raw.device = value instanceof Entity ? value.raw : value;
  }
}
