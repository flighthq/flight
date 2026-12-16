import type { HostMenuSelectCapability, MenuSelect as MenuSelectRaw } from '@flighthq/menu/contract';
import { attachMenuSelect, createMenuSelect, detachMenuSelect, disposeMenuSelect } from '@flighthq/menu/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MenuSelect extends Entity {
  declare readonly raw: MenuSelectRaw;

  constructor(raw: MenuSelectRaw = createMenuSelect()) {
    super(raw);
  }

  static create(): MenuSelect {
    return new MenuSelect(createMenuSelect());
  }

  static override from(raw: MenuSelectRaw): MenuSelect {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MenuSelect(raw);
    if (wrapper instanceof MenuSelect) return wrapper;
    throw new TypeError('Cannot create MenuSelect: the entity already has a different wrapper');
  }

  get onMenuItemSelect(): Signal<string> {
    return this.raw.onMenuItemSelect;
  }

  set onMenuItemSelect(value: Signal<string>) {
    this.raw.onMenuItemSelect = value;
  }

  attach(hostMenuSelect: Readonly<HostMenuSelectCapability>): void {
    attachMenuSelect(hostMenuSelect, this.raw);
  }

  detach(): void {
    detachMenuSelect(this.raw);
  }

  dispose(): void {
    disposeMenuSelect(this.raw);
  }
}
