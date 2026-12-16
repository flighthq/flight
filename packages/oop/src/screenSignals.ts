import type {
  HostScreenChangeCapability,
  ScreenChangeEvent,
  ScreenInfo as ScreenInfoRaw,
  ScreenSignals as ScreenSignalsRaw,
} from '@flighthq/screen/contract';
import {
  attachScreenSignals,
  createScreenSignals,
  detachScreenSignals,
  disposeScreenSignals,
} from '@flighthq/screen/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScreenSignals extends Entity {
  declare readonly raw: ScreenSignalsRaw;

  constructor(raw: ScreenSignalsRaw = createScreenSignals()) {
    super(raw);
  }

  static create(): ScreenSignals {
    return new ScreenSignals(createScreenSignals());
  }

  static override from(raw: ScreenSignalsRaw): ScreenSignals {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScreenSignals(raw);
    if (wrapper instanceof ScreenSignals) return wrapper;
    throw new TypeError('Cannot create ScreenSignals: the entity already has a different wrapper');
  }

  get onScreenAdded(): Signal<Readonly<ScreenInfoRaw>> {
    return this.raw.onScreenAdded;
  }

  set onScreenAdded(value: Signal<Readonly<ScreenInfoRaw>>) {
    this.raw.onScreenAdded = value;
  }

  get onScreenMetricsChanged(): Signal<Readonly<ScreenChangeEvent>> {
    return this.raw.onScreenMetricsChanged;
  }

  set onScreenMetricsChanged(value: Signal<Readonly<ScreenChangeEvent>>) {
    this.raw.onScreenMetricsChanged = value;
  }

  get onScreenRemoved(): Signal<Readonly<ScreenInfoRaw>> {
    return this.raw.onScreenRemoved;
  }

  set onScreenRemoved(value: Signal<Readonly<ScreenInfoRaw>>) {
    this.raw.onScreenRemoved = value;
  }

  attach(hostScreenChange: Readonly<HostScreenChangeCapability>): void {
    attachScreenSignals(hostScreenChange, this.raw);
  }

  detach(): void {
    detachScreenSignals(this.raw);
  }

  dispose(): void {
    disposeScreenSignals(this.raw);
  }
}
