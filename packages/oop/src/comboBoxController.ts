import type {
  ComboBoxController as ComboBoxControllerRaw,
  ComboBoxControllerOptions,
  ComboBoxControllerSignals,
} from '@flighthq/gui/contract';
import {
  createComboBoxController,
  disposeComboBoxController,
  getComboBoxControllerSignals,
  isComboBoxControllerOpen,
  setComboBoxControllerOpen,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ComboBoxController extends Entity {
  declare readonly raw: ComboBoxControllerRaw;

  constructor(raw: ComboBoxControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ComboBoxControllerOptions>): ComboBoxController {
    return new ComboBoxController(createComboBoxController(options));
  }

  static override from(raw: ComboBoxControllerRaw): ComboBoxController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ComboBoxController(raw);
    if (wrapper instanceof ComboBoxController) return wrapper;
    throw new TypeError('Cannot create ComboBoxController: the entity already has a different wrapper');
  }

  get signals(): Readonly<ComboBoxControllerSignals> {
    return getComboBoxControllerSignals(this.raw);
  }

  dispose(): void {
    disposeComboBoxController(this.raw);
  }

  isOpen(): boolean {
    return isComboBoxControllerOpen(this.raw);
  }

  setOpen(open: boolean): void {
    setComboBoxControllerOpen(this.raw, open);
  }
}
