import type {
  ScrollBarController as ScrollBarControllerRaw,
  ScrollBarControllerOptions,
  ScrollBarControllerSignals,
} from '@flighthq/gui/contract';
import {
  createScrollBarController,
  disposeScrollBarController,
  getScrollBarControllerSignals,
  getScrollBarControllerValue,
  setScrollBarControllerValue,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ScrollBarController extends Entity {
  declare readonly raw: ScrollBarControllerRaw;

  constructor(raw: ScrollBarControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ScrollBarControllerOptions>): ScrollBarController {
    return new ScrollBarController(createScrollBarController(options));
  }

  static override from(raw: ScrollBarControllerRaw): ScrollBarController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ScrollBarController(raw);
    if (wrapper instanceof ScrollBarController) return wrapper;
    throw new TypeError('Cannot create ScrollBarController: the entity already has a different wrapper');
  }

  get signals(): Readonly<ScrollBarControllerSignals> {
    return getScrollBarControllerSignals(this.raw);
  }

  get value(): number {
    return getScrollBarControllerValue(this.raw);
  }

  set value(value: number) {
    setScrollBarControllerValue(this.raw, value);
  }

  dispose(): void {
    disposeScrollBarController(this.raw);
  }
}
