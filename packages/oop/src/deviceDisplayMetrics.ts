import type { DeviceDisplayMetrics as DeviceDisplayMetricsRaw, HostDeviceCapability } from '@flighthq/device/contract';
import { createDeviceDisplayMetrics, getDeviceDisplayMetrics } from '@flighthq/device/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class DeviceDisplayMetrics extends Entity {
  declare readonly raw: DeviceDisplayMetricsRaw;

  constructor(raw: DeviceDisplayMetricsRaw = createDeviceDisplayMetrics()) {
    super(raw);
  }

  static create(): DeviceDisplayMetrics {
    return new DeviceDisplayMetrics(createDeviceDisplayMetrics());
  }

  static override from(raw: DeviceDisplayMetricsRaw): DeviceDisplayMetrics {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new DeviceDisplayMetrics(raw);
    if (wrapper instanceof DeviceDisplayMetrics) return wrapper;
    throw new TypeError('Cannot create DeviceDisplayMetrics: the entity already has a different wrapper');
  }

  get colorDepth(): number {
    return this.raw.colorDepth;
  }

  set colorDepth(value: number) {
    this.raw.colorDepth = value;
  }

  get densityDpi(): number {
    return this.raw.densityDpi;
  }

  set densityDpi(value: number) {
    this.raw.densityDpi = value;
  }

  get logicalHeight(): number {
    return this.raw.logicalHeight;
  }

  set logicalHeight(value: number) {
    this.raw.logicalHeight = value;
  }

  get logicalWidth(): number {
    return this.raw.logicalWidth;
  }

  set logicalWidth(value: number) {
    this.raw.logicalWidth = value;
  }

  get physicalHeight(): number {
    return this.raw.physicalHeight;
  }

  set physicalHeight(value: number) {
    this.raw.physicalHeight = value;
  }

  get physicalWidth(): number {
    return this.raw.physicalWidth;
  }

  set physicalWidth(value: number) {
    this.raw.physicalWidth = value;
  }

  get pixelRatio(): number {
    return this.raw.pixelRatio;
  }

  set pixelRatio(value: number) {
    this.raw.pixelRatio = value;
  }

  get(hostDevice: Readonly<HostDeviceCapability>): void {
    getDeviceDisplayMetrics(hostDevice, this.raw);
  }
}
