import type { UdpSocketOptions as UdpSocketOptionsRaw } from '@flighthq/socket/contract';
import { createUdpSocketOptions } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class UdpSocketOptions extends Entity {
  declare readonly raw: UdpSocketOptionsRaw;

  constructor(raw: UdpSocketOptionsRaw) {
    super(raw);
  }

  /** Uses a numeric local IP address. Port zero requests an ephemeral port. */
  static create(host: string, port: number): UdpSocketOptions {
    return new UdpSocketOptions(createUdpSocketOptions(host, port));
  }

  static override from(raw: UdpSocketOptionsRaw): UdpSocketOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new UdpSocketOptions(raw);
    if (wrapper instanceof UdpSocketOptions) return wrapper;
    throw new TypeError('Cannot create UdpSocketOptions: the entity already has a different wrapper');
  }

  get host(): string {
    return this.raw.host;
  }

  set host(value: string) {
    this.raw.host = value;
  }

  get port(): number {
    return this.raw.port;
  }

  set port(value: number) {
    this.raw.port = value;
  }
}
