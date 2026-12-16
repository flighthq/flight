import type {
  HostScreenPermissionChangeCapability,
  ScreenPermissionChange as ScreenPermissionChangeRaw,
  ScreenPermissionState,
} from '@flighthq/screen/contract';
import {
  attachScreenPermissionChange,
  createScreenPermissionChange,
  detachScreenPermissionChange,
  disposeScreenPermissionChange,
} from '@flighthq/screen/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScreenPermissionChange extends Entity {
  declare readonly raw: ScreenPermissionChangeRaw;

  constructor(raw: ScreenPermissionChangeRaw = createScreenPermissionChange()) {
    super(raw);
  }

  static create(): ScreenPermissionChange {
    return new ScreenPermissionChange(createScreenPermissionChange());
  }

  static override from(raw: ScreenPermissionChangeRaw): ScreenPermissionChange {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScreenPermissionChange(raw);
    if (wrapper instanceof ScreenPermissionChange) return wrapper;
    throw new TypeError('Cannot create ScreenPermissionChange: the entity already has a different wrapper');
  }

  get onChange(): Signal<ScreenPermissionState> {
    return this.raw.onChange;
  }

  set onChange(value: Signal<ScreenPermissionState>) {
    this.raw.onChange = value;
  }

  attach(hostScreenPermissionChange: Readonly<HostScreenPermissionChangeCapability>): void {
    attachScreenPermissionChange(hostScreenPermissionChange, this.raw);
  }

  detach(): void {
    detachScreenPermissionChange(this.raw);
  }

  dispose(): void {
    disposeScreenPermissionChange(this.raw);
  }
}
