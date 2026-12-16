import type {
  ConnectivityConnectionType,
  ConnectivityStatus as ConnectivityStatusRaw,
  HostConnectivityStatusCapability,
} from '@flighthq/connectivity/contract';
import { getConnectivityStatus, hasConnectivityStatusChanged } from '@flighthq/connectivity/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ConnectivityStatus extends Entity {
  declare readonly raw: ConnectivityStatusRaw;

  constructor(raw: ConnectivityStatusRaw) {
    super(raw);
  }

  static override from(raw: ConnectivityStatusRaw): ConnectivityStatus {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ConnectivityStatus(raw);
    if (wrapper instanceof ConnectivityStatus) return wrapper;
    throw new TypeError('Cannot create ConnectivityStatus: the entity already has a different wrapper');
  }

  get downlink(): number {
    return this.raw.downlink;
  }

  set downlink(value: number) {
    this.raw.downlink = value;
  }

  get downlinkMax(): number {
    return this.raw.downlinkMax;
  }

  set downlinkMax(value: number) {
    this.raw.downlinkMax = value;
  }

  get effectiveType(): string {
    return this.raw.effectiveType;
  }

  set effectiveType(value: string) {
    this.raw.effectiveType = value;
  }

  get metered(): boolean {
    return this.raw.metered;
  }

  set metered(value: boolean) {
    this.raw.metered = value;
  }

  get online(): boolean | null {
    return this.raw.online;
  }

  set online(value: boolean | null) {
    this.raw.online = value;
  }

  get rtt(): number {
    return this.raw.rtt;
  }

  set rtt(value: number) {
    this.raw.rtt = value;
  }

  get saveData(): boolean {
    return this.raw.saveData;
  }

  set saveData(value: boolean) {
    this.raw.saveData = value;
  }

  get type(): ConnectivityConnectionType {
    return this.raw.type;
  }

  set type(value: ConnectivityConnectionType) {
    this.raw.type = value;
  }

  get(hostConnectivityStatus: Readonly<HostConnectivityStatusCapability>): void {
    getConnectivityStatus(hostConnectivityStatus, this.raw);
  }

  hasChanged(b: ConnectivityStatus | Readonly<ConnectivityStatusRaw>): boolean {
    return hasConnectivityStatusChanged(this.raw, b instanceof Entity ? b.raw : b);
  }
}
