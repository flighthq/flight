import type { UdpDatagram as UdpDatagramRaw } from '@flighthq/socket/contract';
import { getUdpDatagramData, getUdpDatagramHost, getUdpDatagramPort } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class UdpDatagram extends Entity {
  declare readonly raw: UdpDatagramRaw;

  constructor(raw: UdpDatagramRaw) {
    super(raw);
  }

  static override from(raw: UdpDatagramRaw): UdpDatagram {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new UdpDatagram(raw);
    if (wrapper instanceof UdpDatagram) return wrapper;
    throw new TypeError('Cannot create UdpDatagram: the entity already has a different wrapper');
  }

  get buffer(): UdpDatagramRaw['data']['buffer'] {
    return this.raw.data.buffer;
  }

  get byteLength(): number {
    return this.raw.data.byteLength;
  }

  get byteOffset(): number {
    return this.raw.data.byteOffset;
  }

  get BYTES_PER_ELEMENT(): number {
    return this.raw.data.BYTES_PER_ELEMENT;
  }

  get data(): Uint8Array {
    return this.raw.data;
  }

  set data(value: Uint8Array) {
    this.raw.data = value;
  }

  get host(): string {
    return this.raw.host;
  }

  set host(value: string) {
    this.raw.host = value;
  }

  get length(): number {
    return this.raw.data.length;
  }

  get port(): number {
    return this.raw.port;
  }

  set port(value: number) {
    this.raw.port = value;
  }

  getData(): Uint8Array {
    return getUdpDatagramData(this.raw);
  }

  getHost(): string {
    return getUdpDatagramHost(this.raw);
  }

  getPort(): number {
    return getUdpDatagramPort(this.raw);
  }
}
