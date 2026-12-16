import type {
  WindowController as WindowControllerRaw,
  WindowControllerOptions,
  WindowControllerSignals,
} from '@flighthq/gui/contract';
import {
  createWindowController,
  disposeWindowController,
  getWindowControllerSignals,
  setWindowControllerPosition,
  setWindowControllerSize,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class WindowController extends Entity {
  declare readonly raw: WindowControllerRaw;

  constructor(raw: WindowControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<WindowControllerOptions>): WindowController {
    return new WindowController(createWindowController(options));
  }

  static override from(raw: WindowControllerRaw): WindowController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WindowController(raw);
    if (wrapper instanceof WindowController) return wrapper;
    throw new TypeError('Cannot create WindowController: the entity already has a different wrapper');
  }

  get signals(): Readonly<WindowControllerSignals> {
    return getWindowControllerSignals(this.raw);
  }

  dispose(): void {
    disposeWindowController(this.raw);
  }

  setPosition(x: number, y: number): void {
    setWindowControllerPosition(this.raw, x, y);
  }

  setSize(width: number, height: number): void {
    setWindowControllerSize(this.raw, width, height);
  }
}
