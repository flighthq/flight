import type {
  HostSocketCapability,
  Socket as SocketRaw,
  SocketOptions,
  SocketReadyState,
  SocketRuntime,
  SocketSendFailureExplanation,
  SocketSignals,
} from '@flighthq/socket/contract';
import {
  attachSocket,
  closeSocket,
  createSocket,
  detachSocket,
  disposeSocket,
  enableSocketSignals,
  explainSocketSendFailure,
  getSocketReadyState,
  sendSocketMessage,
} from '@flighthq/socket/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Socket extends Entity {
  declare readonly raw: SocketRaw;

  constructor(raw: SocketRaw) {
    super(raw);
  }

  static create(hostSocket: Readonly<HostSocketCapability>, options: Readonly<SocketOptions>): Socket {
    return new Socket(createSocket(hostSocket, options));
  }

  static override from(raw: SocketRaw): Socket {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Socket(raw);
    if (wrapper instanceof Socket) return wrapper;
    throw new TypeError('Cannot create Socket: the entity already has a different wrapper');
  }

  get readyState(): SocketReadyState {
    return getSocketReadyState(this.raw);
  }

  get runtime(): SocketRuntime {
    return this.raw.runtime;
  }

  set runtime(value: SocketRuntime) {
    this.raw.runtime = value;
  }

  get url(): string {
    return this.raw.url;
  }

  set url(value: string) {
    this.raw.url = value;
  }

  attach(): void {
    attachSocket(this.raw);
  }

  close(code?: number, reason?: string): void {
    closeSocket(this.raw, code, reason);
  }

  detach(): void {
    detachSocket(this.raw);
  }

  dispose(): void {
    disposeSocket(this.raw);
  }

  enableSignals(): SocketSignals {
    return enableSocketSignals(this.raw);
  }

  explainSendFailure(): SocketSendFailureExplanation | null {
    return explainSocketSendFailure(this.raw);
  }

  sendMessage(data: string | ArrayBuffer): boolean {
    return sendSocketMessage(this.raw, data);
  }
}
