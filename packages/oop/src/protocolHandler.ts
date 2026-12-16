import type { HostProtocolOpenCapability, ProtocolHandler as ProtocolHandlerRaw } from '@flighthq/protocol/contract';
import {
  attachProtocolHandler,
  createProtocolHandler,
  detachProtocolHandler,
  disposeProtocolHandler,
} from '@flighthq/protocol/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ProtocolHandler extends Entity {
  declare readonly raw: ProtocolHandlerRaw;

  constructor(raw: ProtocolHandlerRaw = createProtocolHandler()) {
    super(raw);
  }

  static create(): ProtocolHandler {
    return new ProtocolHandler(createProtocolHandler());
  }

  static override from(raw: ProtocolHandlerRaw): ProtocolHandler {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ProtocolHandler(raw);
    if (wrapper instanceof ProtocolHandler) return wrapper;
    throw new TypeError('Cannot create ProtocolHandler: the entity already has a different wrapper');
  }

  get onOpenUrl(): Signal<string> {
    return this.raw.onOpenUrl;
  }

  set onOpenUrl(value: Signal<string>) {
    this.raw.onOpenUrl = value;
  }

  attach(hostProtocolOpen: Readonly<HostProtocolOpenCapability>): void {
    attachProtocolHandler(hostProtocolOpen, this.raw);
  }

  detach(): void {
    detachProtocolHandler(this.raw);
  }

  dispose(): void {
    disposeProtocolHandler(this.raw);
  }
}
