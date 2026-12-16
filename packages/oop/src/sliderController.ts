import type {
  SliderController as SliderControllerRaw,
  SliderControllerOptions,
  SliderControllerSignals,
} from '@flighthq/gui/contract';
import {
  createSliderController,
  disposeSliderController,
  getSliderControllerSignals,
  getSliderControllerValue,
  setSliderControllerValue,
} from '@flighthq/gui/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SliderController extends Entity {
  declare readonly raw: SliderControllerRaw;

  constructor(raw: SliderControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<SliderControllerOptions>): SliderController {
    return new SliderController(createSliderController(options));
  }

  static override from(raw: SliderControllerRaw): SliderController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SliderController(raw);
    if (wrapper instanceof SliderController) return wrapper;
    throw new TypeError('Cannot create SliderController: the entity already has a different wrapper');
  }

  get signals(): Readonly<SliderControllerSignals> {
    return getSliderControllerSignals(this.raw);
  }

  get value(): number {
    return getSliderControllerValue(this.raw);
  }

  set value(value: number) {
    setSliderControllerValue(this.raw, value);
  }

  dispose(): void {
    disposeSliderController(this.raw);
  }
}
