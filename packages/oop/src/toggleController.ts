import type {
  ToggleController as ToggleControllerRaw,
  ToggleControllerOptions,
  ToggleControllerSignals,
} from '@flighthq/gui/contract';
import {
  createToggleController,
  disposeToggleController,
  getToggleControllerSignals,
  isToggleControllerChecked,
  setToggleControllerChecked,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ToggleController extends Entity {
  declare readonly raw: ToggleControllerRaw;

  constructor(raw: ToggleControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ToggleControllerOptions>): ToggleController {
    return new ToggleController(createToggleController(options));
  }

  static override from(raw: ToggleControllerRaw): ToggleController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ToggleController(raw);
    if (wrapper instanceof ToggleController) return wrapper;
    throw new TypeError('Cannot create ToggleController: the entity already has a different wrapper');
  }

  get signals(): Readonly<ToggleControllerSignals> {
    return getToggleControllerSignals(this.raw);
  }

  dispose(): void {
    disposeToggleController(this.raw);
  }

  isChecked(): boolean {
    return isToggleControllerChecked(this.raw);
  }

  setChecked(checked: boolean): void {
    setToggleControllerChecked(this.raw, checked);
  }
}
