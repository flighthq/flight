import type { Signal } from '@flighthq/signals/contract';
import type {
  TcpSocketAccepted as TcpSocketAcceptedRaw,
  TcpSocketConnection as TcpSocketConnectionRaw,
} from '@flighthq/socket/contract';
import { closeTcpSocketConnection, takeTcpSocketConnection } from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { TcpSocketAccepted } from './tcpSocketAccepted.ts';

export class TcpSocketConnection extends Entity {
  declare readonly raw: TcpSocketConnectionRaw;

  constructor(raw: TcpSocketConnectionRaw) {
    super(raw);
  }

  static override from(raw: TcpSocketConnectionRaw): TcpSocketConnection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TcpSocketConnection(raw);
    if (wrapper instanceof TcpSocketConnection) return wrapper;
    throw new TypeError('Cannot create TcpSocketConnection: the entity already has a different wrapper');
  }

  static take(accepted: TcpSocketAccepted | TcpSocketAcceptedRaw): TcpSocketConnection | null {
    const raw = takeTcpSocketConnection(accepted instanceof Entity ? accepted.raw : accepted);
    return raw === null || raw === undefined ? raw : TcpSocketConnection.from(raw);
  }

  get closeTcpSocketConnection(): TcpSocketConnectionRaw['closeTcpSocketConnection'] {
    return this.raw.closeTcpSocketConnection;
  }

  get onTcpSocketConnectionClose(): Signal<void> | undefined {
    return this.raw.onTcpSocketConnectionClose;
  }

  get readable(): ReadableStream<Uint8Array> {
    return this.raw.readable;
  }

  get writable(): WritableStream<Uint8Array> {
    return this.raw.writable;
  }

  close(): void {
    closeTcpSocketConnection(this.raw);
  }
}
