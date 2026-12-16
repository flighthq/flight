import type {
  TreeViewController as TreeViewControllerRaw,
  TreeViewControllerItem,
  TreeViewControllerOptions,
  TreeViewControllerSignals,
} from '@flighthq/gui/contract';
import {
  createTreeViewController,
  disposeTreeViewController,
  getTreeViewControllerSelectedItem,
  getTreeViewControllerSignals,
  isTreeViewControllerItemExpanded,
  setTreeViewControllerItemExpanded,
  setTreeViewControllerSelectedItem,
  toggleTreeViewControllerItem,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TreeViewController extends Entity {
  declare readonly raw: TreeViewControllerRaw;

  constructor(raw: TreeViewControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<TreeViewControllerOptions>): TreeViewController {
    return new TreeViewController(createTreeViewController(options));
  }

  static override from(raw: TreeViewControllerRaw): TreeViewController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TreeViewController(raw);
    if (wrapper instanceof TreeViewController) return wrapper;
    throw new TypeError('Cannot create TreeViewController: the entity already has a different wrapper');
  }

  get selectedItem(): Readonly<TreeViewControllerItem> | null {
    return getTreeViewControllerSelectedItem(this.raw);
  }

  set selectedItem(item: Readonly<TreeViewControllerItem> | null) {
    setTreeViewControllerSelectedItem(this.raw, item);
  }

  get signals(): Readonly<TreeViewControllerSignals> {
    return getTreeViewControllerSignals(this.raw);
  }

  dispose(): void {
    disposeTreeViewController(this.raw);
  }

  isItemExpanded(item: Readonly<TreeViewControllerItem>): boolean {
    return isTreeViewControllerItemExpanded(this.raw, item);
  }

  setItemExpanded(item: Readonly<TreeViewControllerItem>, expanded: boolean): void {
    setTreeViewControllerItemExpanded(this.raw, item, expanded);
  }

  toggleItem(item: Readonly<TreeViewControllerItem>): void {
    toggleTreeViewControllerItem(this.raw, item);
  }
}
