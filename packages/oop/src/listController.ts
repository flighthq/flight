import type {
  ListController as ListControllerRaw,
  ListControllerOptions,
  ListControllerSignals,
} from '@flighthq/gui/contract';
import {
  createListController,
  disposeListController,
  getListControllerSelectedIndex,
  getListControllerSignals,
  setListControllerSelectedIndex,
  setListControllerVisible,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ListController extends Entity {
  declare readonly raw: ListControllerRaw;

  constructor(raw: ListControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ListControllerOptions>): ListController {
    return new ListController(createListController(options));
  }

  static override from(raw: ListControllerRaw): ListController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ListController(raw);
    if (wrapper instanceof ListController) return wrapper;
    throw new TypeError('Cannot create ListController: the entity already has a different wrapper');
  }

  get selectedIndex(): number {
    return getListControllerSelectedIndex(this.raw);
  }

  set selectedIndex(index: number) {
    setListControllerSelectedIndex(this.raw, index);
  }

  get signals(): Readonly<ListControllerSignals> {
    return getListControllerSignals(this.raw);
  }

  dispose(): void {
    disposeListController(this.raw);
  }

  setVisible(visible: boolean): void {
    setListControllerVisible(this.raw, visible);
  }
}
