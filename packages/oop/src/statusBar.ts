import type { Signal } from '@flighthq/signals/contract';
import type {
  HostStatusBarChangeCapability,
  HostStatusBarInfoCapability,
  StatusBar as StatusBarRaw,
  StatusBarInfo,
} from '@flighthq/statusbar/contract';
import { attachStatusBar, createStatusBar, detachStatusBar, disposeStatusBar } from '@flighthq/statusbar/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class StatusBar extends Entity {
  declare readonly raw: StatusBarRaw;

  constructor(raw: StatusBarRaw = createStatusBar()) {
    super(raw);
  }

  static create(): StatusBar {
    return new StatusBar(createStatusBar());
  }

  static override from(raw: StatusBarRaw): StatusBar {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new StatusBar(raw);
    if (wrapper instanceof StatusBar) return wrapper;
    throw new TypeError('Cannot create StatusBar: the entity already has a different wrapper');
  }

  get onChange(): Signal<Readonly<StatusBarInfo>> {
    return this.raw.onChange;
  }

  set onChange(value: Signal<Readonly<StatusBarInfo>>) {
    this.raw.onChange = value;
  }

  attach(
    hostStatusBarChange: Readonly<HostStatusBarChangeCapability>,
    hostStatusBarInfo: Readonly<HostStatusBarInfoCapability>,
  ): void {
    attachStatusBar(hostStatusBarChange, hostStatusBarInfo, this.raw);
  }

  detach(): void {
    detachStatusBar(this.raw);
  }

  dispose(): void {
    disposeStatusBar(this.raw);
  }
}
