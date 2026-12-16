import type {
  Connectivity as ConnectivityRaw,
  ConnectivityConnectionType,
  ConnectivityStatus as ConnectivityStatusRaw,
  HostConnectivityChangeCapability,
  HostConnectivityStatusCapability,
} from '@flighthq/connectivity/contract';
import {
  attachConnectivity,
  createConnectivity,
  detachConnectivity,
  disposeConnectivity,
} from '@flighthq/connectivity/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Connectivity extends Entity {
  declare readonly raw: ConnectivityRaw;

  constructor(raw: ConnectivityRaw = createConnectivity()) {
    super(raw);
  }

  static create(): Connectivity {
    return new Connectivity(createConnectivity());
  }

  static override from(raw: ConnectivityRaw): Connectivity {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Connectivity(raw);
    if (wrapper instanceof Connectivity) return wrapper;
    throw new TypeError('Cannot create Connectivity: the entity already has a different wrapper');
  }

  get onChange(): Signal<Readonly<ConnectivityStatusRaw>> {
    return this.raw.onChange;
  }

  set onChange(value: Signal<Readonly<ConnectivityStatusRaw>>) {
    this.raw.onChange = value;
  }

  get onConnectionTypeChange(): Signal<ConnectivityConnectionType> {
    return this.raw.onConnectionTypeChange;
  }

  set onConnectionTypeChange(value: Signal<ConnectivityConnectionType>) {
    this.raw.onConnectionTypeChange = value;
  }

  get onMeteredChange(): Signal<boolean> {
    return this.raw.onMeteredChange;
  }

  set onMeteredChange(value: Signal<boolean>) {
    this.raw.onMeteredChange = value;
  }

  get onOffline(): Signal<void> {
    return this.raw.onOffline;
  }

  set onOffline(value: Signal<void>) {
    this.raw.onOffline = value;
  }

  get onOnline(): Signal<void> {
    return this.raw.onOnline;
  }

  set onOnline(value: Signal<void>) {
    this.raw.onOnline = value;
  }

  attach(
    hostConnectivityStatus: Readonly<HostConnectivityStatusCapability>,
    hostConnectivityChange: Readonly<HostConnectivityChangeCapability>,
  ): boolean {
    return attachConnectivity(hostConnectivityStatus, hostConnectivityChange, this.raw);
  }

  detach(): void {
    detachConnectivity(this.raw);
  }

  dispose(): void {
    disposeConnectivity(this.raw);
  }
}
