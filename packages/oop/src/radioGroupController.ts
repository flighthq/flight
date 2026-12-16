import type {
  RadioGroupController as RadioGroupControllerRaw,
  RadioGroupControllerOptions,
  RadioGroupControllerSignals,
} from '@flighthq/gui/contract';
import {
  createRadioGroupController,
  disposeRadioGroupController,
  getRadioGroupControllerSelectedIndex,
  getRadioGroupControllerSignals,
  setRadioGroupControllerSelectedIndex,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RadioGroupController extends Entity {
  declare readonly raw: RadioGroupControllerRaw;

  constructor(raw: RadioGroupControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<RadioGroupControllerOptions>): RadioGroupController {
    return new RadioGroupController(createRadioGroupController(options));
  }

  static override from(raw: RadioGroupControllerRaw): RadioGroupController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RadioGroupController(raw);
    if (wrapper instanceof RadioGroupController) return wrapper;
    throw new TypeError('Cannot create RadioGroupController: the entity already has a different wrapper');
  }

  get selectedIndex(): number {
    return getRadioGroupControllerSelectedIndex(this.raw);
  }

  set selectedIndex(index: number) {
    setRadioGroupControllerSelectedIndex(this.raw, index);
  }

  get signals(): Readonly<RadioGroupControllerSignals> {
    return getRadioGroupControllerSignals(this.raw);
  }

  dispose(): void {
    disposeRadioGroupController(this.raw);
  }
}
