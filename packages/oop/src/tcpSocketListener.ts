import type { Signal } from '@flighthq/signals/contract';
import type {
  TcpSocketAccepted as TcpSocketAcceptedRaw,
  TcpSocketListener as TcpSocketListenerRaw,
} from '@flighthq/socket/contract';
import {
  closeTcpSocketListener,
  getTcpSocketListenerLocalHost,
  getTcpSocketListenerLocalPort,
} from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TcpSocketListener extends Entity {
  declare readonly raw: TcpSocketListenerRaw;

  constructor(raw: TcpSocketListenerRaw) {
    super(raw);
  }

  static override from(raw: TcpSocketListenerRaw): TcpSocketListener {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TcpSocketListener(raw);
    if (wrapper instanceof TcpSocketListener) return wrapper;
    throw new TypeError('Cannot create TcpSocketListener: the entity already has a different wrapper');
  }

  get close(): TcpSocketListenerRaw['close'] {
    return this.raw.close;
  }

  get localHost(): string {
    return this.raw.localHost;
  }

  get localPort(): number {
    return this.raw.localPort;
  }

  get onTcpSocketAccepted(): Signal<TcpSocketAcceptedRaw> {
    return this.raw.onTcpSocketAccepted;
  }

  get onTcpSocketListenerClose(): Signal<void> {
    return this.raw.onTcpSocketListenerClose;
  }

  closeTcpSocketListener(): void {
    closeTcpSocketListener(this.raw);
  }

  getLocalHost(): string {
    return getTcpSocketListenerLocalHost(this.raw);
  }

  getLocalPort(): number {
    return getTcpSocketListenerLocalPort(this.raw);
  }
}
