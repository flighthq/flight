import type {
  TabBarController as TabBarControllerRaw,
  TabBarControllerOptions,
  TabBarControllerSignals,
} from '@flighthq/gui/contract';
import {
  createTabBarController,
  disposeTabBarController,
  getTabBarControllerSelectedIndex,
  getTabBarControllerSignals,
  setTabBarControllerSelectedIndex,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TabBarController extends Entity {
  declare readonly raw: TabBarControllerRaw;

  constructor(raw: TabBarControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<TabBarControllerOptions>): TabBarController {
    return new TabBarController(createTabBarController(options));
  }

  static override from(raw: TabBarControllerRaw): TabBarController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TabBarController(raw);
    if (wrapper instanceof TabBarController) return wrapper;
    throw new TypeError('Cannot create TabBarController: the entity already has a different wrapper');
  }

  get selectedIndex(): number {
    return getTabBarControllerSelectedIndex(this.raw);
  }

  set selectedIndex(index: number) {
    setTabBarControllerSelectedIndex(this.raw, index);
  }

  get signals(): Readonly<TabBarControllerSignals> {
    return getTabBarControllerSignals(this.raw);
  }

  dispose(): void {
    disposeTabBarController(this.raw);
  }
}
