import type { HostMenuHighlightCapability, MenuHighlight as MenuHighlightRaw } from '@flighthq/menu/contract';
import {
  attachMenuHighlight,
  createMenuHighlight,
  detachMenuHighlight,
  disposeMenuHighlight,
} from '@flighthq/menu/contract';
import type { Signal } from '@flighthq/signals/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MenuHighlight extends Entity {
  declare readonly raw: MenuHighlightRaw;

  constructor(raw: MenuHighlightRaw = createMenuHighlight()) {
    super(raw);
  }

  static create(): MenuHighlight {
    return new MenuHighlight(createMenuHighlight());
  }

  static override from(raw: MenuHighlightRaw): MenuHighlight {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MenuHighlight(raw);
    if (wrapper instanceof MenuHighlight) return wrapper;
    throw new TypeError('Cannot create MenuHighlight: the entity already has a different wrapper');
  }

  get onMenuItemHighlight(): Signal<string> {
    return this.raw.onMenuItemHighlight;
  }

  set onMenuItemHighlight(value: Signal<string>) {
    this.raw.onMenuItemHighlight = value;
  }

  attach(hostMenuHighlight: Readonly<HostMenuHighlightCapability>): void {
    attachMenuHighlight(hostMenuHighlight, this.raw);
  }

  detach(): void {
    detachMenuHighlight(this.raw);
  }

  dispose(): void {
    disposeMenuHighlight(this.raw);
  }
}
