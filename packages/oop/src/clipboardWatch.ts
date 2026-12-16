import type { ClipboardWatch as ClipboardWatchRaw, HostClipboardChangeCapability } from '@flighthq/clipboard/contract';
import {
  attachClipboardWatch,
  createClipboardWatch,
  detachClipboardWatch,
  disposeClipboardWatch,
} from '@flighthq/clipboard/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ClipboardWatch extends Entity {
  declare readonly raw: ClipboardWatchRaw;

  constructor(raw: ClipboardWatchRaw = createClipboardWatch()) {
    super(raw);
  }

  static create(): ClipboardWatch {
    return new ClipboardWatch(createClipboardWatch());
  }

  static override from(raw: ClipboardWatchRaw): ClipboardWatch {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ClipboardWatch(raw);
    if (wrapper instanceof ClipboardWatch) return wrapper;
    throw new TypeError('Cannot create ClipboardWatch: the entity already has a different wrapper');
  }

  get onChange(): Signal<void> {
    return this.raw.onChange;
  }

  set onChange(value: Signal<void>) {
    this.raw.onChange = value;
  }

  attach(hostClipboardChange: Readonly<Required<Pick<HostClipboardChangeCapability, 'subscribe'>>>): void {
    attachClipboardWatch(hostClipboardChange, this.raw);
  }

  detach(): void {
    detachClipboardWatch(this.raw);
  }

  dispose(): void {
    disposeClipboardWatch(this.raw);
  }
}
