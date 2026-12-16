import type { Signal } from '@flighthq/signals/contract';
import type {
  HostSocketDatagramCapability,
  UdpDatagram as UdpDatagramRaw,
  UdpSocket as UdpSocketRaw,
  UdpSocketOptions as UdpSocketOptionsRaw,
} from '@flighthq/socket/contract';
import { bindUdpSocket, closeUdpSocket, getUdpSocketLocalHost, getUdpSocketLocalPort } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { UdpSocketOptions } from './udpSocketOptions.ts';

export class UdpSocket extends Entity {
  declare readonly raw: UdpSocketRaw;

  constructor(raw: UdpSocketRaw) {
    super(raw);
  }

  static bindUdpSocket(
    hostSocketDatagram: Readonly<HostSocketDatagramCapability> | null | undefined,
    options: UdpSocketOptions | Readonly<UdpSocketOptionsRaw>,
  ): UdpSocket | null {
    const raw = bindUdpSocket(hostSocketDatagram, options instanceof Entity ? options.raw : options);
    return raw === null || raw === undefined ? raw : UdpSocket.from(raw);
  }

  static override from(raw: UdpSocketRaw): UdpSocket {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new UdpSocket(raw);
    if (wrapper instanceof UdpSocket) return wrapper;
    throw new TypeError('Cannot create UdpSocket: the entity already has a different wrapper');
  }

  get close(): UdpSocketRaw['close'] {
    return this.raw.close;
  }

  get localHost(): string {
    return this.raw.localHost;
  }

  get localPort(): number {
    return this.raw.localPort;
  }

  get onUdpDatagram(): Signal<UdpDatagramRaw> {
    return this.raw.onUdpDatagram;
  }

  get onUdpSocketClose(): Signal<void> {
    return this.raw.onUdpSocketClose;
  }

  get send(): UdpSocketRaw['send'] {
    return this.raw.send;
  }

  closeUdpSocket(): void {
    closeUdpSocket(this.raw);
  }

  getLocalHost(): string {
    return getUdpSocketLocalHost(this.raw);
  }

  getLocalPort(): number {
    return getUdpSocketLocalPort(this.raw);
  }
}
