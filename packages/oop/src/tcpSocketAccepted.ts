import type {
  TcpSocketAccepted as TcpSocketAcceptedRaw,
  TcpSocketConnection as TcpSocketConnectionRaw,
} from '@flighthq/socket/contract';
import { getTcpSocketAcceptedHost, getTcpSocketAcceptedPort } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { TcpSocketConnection } from './tcpSocketConnection.ts';

export class TcpSocketAccepted extends Entity {
  declare readonly raw: TcpSocketAcceptedRaw;

  constructor(raw: TcpSocketAcceptedRaw) {
    super(raw);
  }

  static override from(raw: TcpSocketAcceptedRaw): TcpSocketAccepted {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TcpSocketAccepted(raw);
    if (wrapper instanceof TcpSocketAccepted) return wrapper;
    throw new TypeError('Cannot create TcpSocketAccepted: the entity already has a different wrapper');
  }

  get connection(): TcpSocketConnection | null {
    const raw = this.raw.connection;
    return raw === null || raw === undefined ? raw : TcpSocketConnection.from(raw);
  }

  set connection(value: TcpSocketConnection | TcpSocketConnectionRaw | null) {
    this.raw.connection = value instanceof Entity ? value.raw : value;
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

  getHost(): string {
    return getTcpSocketAcceptedHost(this.raw);
  }

  getPort(): number {
    return getTcpSocketAcceptedPort(this.raw);
  }
}
