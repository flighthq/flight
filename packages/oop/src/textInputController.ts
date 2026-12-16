import type {
  TextInputController as TextInputControllerRaw,
  TextInputControllerOptions,
  TextInputControllerSignals,
} from '@flighthq/gui/contract';
import {
  blurTextInputController,
  createTextInputController,
  dispatchTextInputControllerKeyDown,
  dispatchTextInputControllerText,
  disposeTextInputController,
  focusTextInputController,
  getTextInputControllerSignals,
} from '@flighthq/gui/contract';
import type { InputKeyboardData } from '@flighthq/input/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextInputController extends Entity {
  declare readonly raw: TextInputControllerRaw;

  constructor(raw: TextInputControllerRaw) {
    super(raw);
  }

  static create(options: Readonly<TextInputControllerOptions>): TextInputController {
    return new TextInputController(createTextInputController(options));
  }

  static override from(raw: TextInputControllerRaw): TextInputController {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextInputController(raw);
    if (wrapper instanceof TextInputController) return wrapper;
    throw new TypeError('Cannot create TextInputController: the entity already has a different wrapper');
  }

  get signals(): Readonly<TextInputControllerSignals> {
    return getTextInputControllerSignals(this.raw);
  }

  blur(): void {
    blurTextInputController(this.raw);
  }

  dispatchKeyDown(data: Readonly<InputKeyboardData>): boolean {
    return dispatchTextInputControllerKeyDown(this.raw, data);
  }

  dispatchText(text: string): boolean {
    return dispatchTextInputControllerText(this.raw, text);
  }

  dispose(): void {
    disposeTextInputController(this.raw);
  }

  focus(): void {
    focusTextInputController(this.raw);
  }
}
