import type { TcpSocketOptions as TcpSocketOptionsRaw } from '@flighthq/socket/contract';
import { createTcpSocketOptions } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TcpSocketOptions extends Entity {
  declare readonly raw: TcpSocketOptionsRaw;

  constructor(raw: TcpSocketOptionsRaw) {
    super(raw);
  }

  static create(host: string, port: number): TcpSocketOptions {
    return new TcpSocketOptions(createTcpSocketOptions(host, port));
  }

  static override from(raw: TcpSocketOptionsRaw): TcpSocketOptions {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TcpSocketOptions(raw);
    if (wrapper instanceof TcpSocketOptions) return wrapper;
    throw new TypeError('Cannot create TcpSocketOptions: the entity already has a different wrapper');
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
