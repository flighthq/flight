import type {
  FocusDirection,
  FocusManager as FocusManagerRaw,
  FocusManagerOptions,
} from '@flighthq/interaction/contract';
import {
  clearFocus,
  createFocusManager,
  focusNextNode,
  focusNodeInDirection,
  focusPreviousNode,
  getFocusOrder,
} from '@flighthq/interaction/contract';
import type { NodeAny } from '@flighthq/node/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class FocusManager extends Entity {
  declare readonly raw: FocusManagerRaw<any>;

  constructor(raw: FocusManagerRaw<any>) {
    super(raw);
  }

  static create<N extends NodeAny>(root: N, options?: Readonly<FocusManagerOptions>): FocusManager {
    return new FocusManager(createFocusManager(root, options));
  }

  static override from(raw: FocusManagerRaw<any>): FocusManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new FocusManager(raw);
    if (wrapper instanceof FocusManager) return wrapper;
    throw new TypeError('Cannot create FocusManager: the entity already has a different wrapper');
  }

  get focused(): FocusManagerRaw<any>['focused'] {
    return this.raw.focused;
  }

  set focused(value: FocusManagerRaw<any>['focused']) {
    this.raw.focused = value;
  }

  get root(): FocusManagerRaw<any>['root'] {
    return this.raw.root;
  }

  set root(value: FocusManagerRaw<any>['root']) {
    this.raw.root = value;
  }

  get wrap(): boolean {
    return this.raw.wrap;
  }

  set wrap(value: boolean) {
    this.raw.wrap = value;
  }

  /** Clears focus: the previously focused node (if any) receives `onFocusOut` and the manager holds none. */
  clear(): void {
    clearFocus(this.raw);
  }

  /**
   * Fills `out` (cleared first) with the manager's focus stops in tab order and returns it: every focusable,
   * enabled node in the subtree, with explicit `tabIndex >= 0` stops sorted ascending ahead of the natural
   * tree-order stops (`tabIndex -1`). A disabled node and its whole subtree are skipped. This is the engine
   * primitive the navigation functions walk; call it directly to render a focus ring or inspect tab order.
   **/
  getOrder(out?: any[]): any[] {
    return getFocusOrder(this.raw, out);
  }

  /**
   * Moves focus to the next stop in tab order and returns it, or `null` if there is nowhere to go (no
   * focusable nodes, or already at the last stop with `wrap` off). With nothing focused, focuses the first.
   **/
  nextNode(): any | null {
    return focusNextNode(this.raw);
  }

  /**
   * Moves focus to the nearest focus stop in `direction` from the focused node's world-bounds center and
   * returns it, or `null` when nothing is focused yet or no stop lies that way. The D-pad / analog-stick
   * navigation model: candidates are scored by distance along the axis plus a perpendicular-offset penalty,
   * so the most directly-aligned stop wins.
   **/
  nodeInDirection(direction: FocusDirection): any | null {
    return focusNodeInDirection(this.raw, direction);
  }

  /** Moves focus to the previous stop in tab order; the reverse of `focusNextNode`. */
  previousNode(): any | null {
    return focusPreviousNode(this.raw);
  }
}
