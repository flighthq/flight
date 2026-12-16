import type { SignalConnection as SignalConnectionRaw } from '@flighthq/signals/contract';
import { disconnectSignalConnection, pauseSignalConnection, resumeSignalConnection } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SignalConnection extends Entity {
  declare readonly raw: SignalConnectionRaw;

  constructor(raw: SignalConnectionRaw) {
    super(raw);
  }

  static override from(raw: SignalConnectionRaw): SignalConnection {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SignalConnection(raw);
    if (wrapper instanceof SignalConnection) return wrapper;
    throw new TypeError('Cannot create SignalConnection: the entity already has a different wrapper');
  }

  get disconnect(): () => void {
    return this.raw.disconnect;
  }

  set disconnect(value: () => void) {
    this.raw.disconnect = value;
  }

  get isConnected(): () => boolean {
    return this.raw.isConnected;
  }

  set isConnected(value: () => boolean) {
    this.raw.isConnected = value;
  }

  get paused(): boolean {
    return this.raw.paused;
  }

  set paused(value: boolean) {
    this.raw.paused = value;
  }

  get setPaused(): (arg0: boolean) => void {
    return this.raw.setPaused;
  }

  set setPaused(value: (arg0: boolean) => void) {
    this.raw.setPaused = value;
  }

  disconnectSignalConnection(): void {
    disconnectSignalConnection(this.raw);
  }

  pause(): void {
    pauseSignalConnection(this.raw);
  }

  resume(): void {
    resumeSignalConnection(this.raw);
  }
}
