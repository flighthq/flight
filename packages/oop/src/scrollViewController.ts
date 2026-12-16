import type {
  ScrollViewController as ScrollViewControllerRaw,
  ScrollViewControllerOptions,
  ScrollViewControllerSignals,
} from '@flighthq/gui/contract';
import {
  createScrollViewController,
  disposeScrollViewController,
  getScrollViewControllerSignals,
  getScrollViewControllerX,
  getScrollViewControllerY,
  setScrollViewControllerPosition,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScrollViewController extends Entity {
  declare readonly raw: ScrollViewControllerRaw;

  constructor(raw: ScrollViewControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ScrollViewControllerOptions>): ScrollViewController {
    return new ScrollViewController(createScrollViewController(options));
  }

  static override from(raw: ScrollViewControllerRaw): ScrollViewController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScrollViewController(raw);
    if (wrapper instanceof ScrollViewController) return wrapper;
    throw new TypeError('Cannot create ScrollViewController: the entity already has a different wrapper');
  }

  get signals(): Readonly<ScrollViewControllerSignals> {
    return getScrollViewControllerSignals(this.raw);
  }

  get x(): number {
    return getScrollViewControllerX(this.raw);
  }

  get y(): number {
    return getScrollViewControllerY(this.raw);
  }

  dispose(): void {
    disposeScrollViewController(this.raw);
  }

  setPosition(x: number, y: number): void {
    setScrollViewControllerPosition(this.raw, x, y);
  }
}
