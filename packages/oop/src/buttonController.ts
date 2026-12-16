import type {
  ButtonController as ButtonControllerRaw,
  ButtonControllerOptions,
  ButtonControllerSignals,
} from '@flighthq/gui/contract';
import {
  createButtonController,
  disposeButtonController,
  getButtonControllerSignals,
  isButtonControllerDisabled,
  setButtonControllerDisabled,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class ButtonController extends Entity {
  declare readonly raw: ButtonControllerRaw;

  constructor(raw: ButtonControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<ButtonControllerOptions>): ButtonController {
    return new ButtonController(createButtonController(options));
  }

  static override from(raw: ButtonControllerRaw): ButtonController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ButtonController(raw);
    if (wrapper instanceof ButtonController) return wrapper;
    throw new TypeError('Cannot create ButtonController: the entity already has a different wrapper');
  }

  get signals(): Readonly<ButtonControllerSignals> {
    return getButtonControllerSignals(this.raw);
  }

  dispose(): void {
    disposeButtonController(this.raw);
  }

  isDisabled(): boolean {
    return isButtonControllerDisabled(this.raw);
  }

  setDisabled(disabled: boolean): void {
    setButtonControllerDisabled(this.raw, disabled);
  }
}
