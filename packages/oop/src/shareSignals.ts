import type { ShareResult, ShareSignals as ShareSignalsRaw } from '@flighthq/share/contract';
import {
  attachShareSignals,
  detachShareSignals,
  disposeShareSignals,
  enableShareSignals,
} from '@flighthq/share/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ShareSignals extends Entity {
  declare readonly raw: ShareSignalsRaw;

  constructor(raw: ShareSignalsRaw) {
    super(raw);
  }

  static enable(): ShareSignals {
    return ShareSignals.from(enableShareSignals());
  }

  static override from(raw: ShareSignalsRaw): ShareSignals {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ShareSignals(raw);
    if (wrapper instanceof ShareSignals) return wrapper;
    throw new TypeError('Cannot create ShareSignals: the entity already has a different wrapper');
  }

  get onShareResult(): Signal<Readonly<ShareResult>> {
    return this.raw.onShareResult;
  }

  set onShareResult(value: Signal<Readonly<ShareResult>>) {
    this.raw.onShareResult = value;
  }

  attach(): void {
    attachShareSignals(this.raw);
  }

  detach(): void {
    detachShareSignals(this.raw);
  }

  dispose(): void {
    disposeShareSignals(this.raw);
  }
}
