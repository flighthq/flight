import type { InputKeyboardData } from '@flighthq/input/contract';
import type { RichText as RichTextRaw } from '@flighthq/text/contract';
import type { TextInputCopyCallback, TextInputManager as TextInputManagerRaw } from '@flighthq/textinput/contract';
import {
  blurTextInput,
  createTextInputManager,
  dispatchTextInput,
  dispatchTextInputKeyDown,
  dispatchTextInputPointerDown,
  dispatchTextInputPointerMove,
  dispatchTextInputWheel,
  focusTextInput,
} from '@flighthq/textinput/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { RichText } from './richText.ts';

export class TextInputManager extends Entity {
  declare readonly raw: TextInputManagerRaw;

  constructor(raw: TextInputManagerRaw = createTextInputManager()) {
    super(raw);
  }

  static create(): TextInputManager {
    return new TextInputManager(createTextInputManager());
  }

  static override from(raw: TextInputManagerRaw): TextInputManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextInputManager(raw);
    if (wrapper instanceof TextInputManager) return wrapper;
    throw new TypeError('Cannot create TextInputManager: the entity already has a different wrapper');
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get focused(): RichText | null {
    const raw = this.raw.focused;
    return raw === null || raw === undefined ? raw : RichText.from(raw);
  }

  set focused(value: RichText | RichTextRaw | null) {
    this.raw.focused = value instanceof Entity ? value.raw : value;
  }

  blur(): void {
    blurTextInput(this.raw);
  }

  dispatch(text: string): boolean {
    return dispatchTextInput(this.raw, text);
  }

  dispatchKeyDown(data: Readonly<InputKeyboardData>, clipboardText?: string, onCopy?: TextInputCopyCallback): boolean {
    return dispatchTextInputKeyDown(this.raw, data, clipboardText, onCopy);
  }

  dispatchPointerDown(target: RichText | RichTextRaw, x: number, y: number, extend: boolean, clickCount: number): void {
    dispatchTextInputPointerDown(this.raw, target instanceof Entity ? target.raw : target, x, y, extend, clickCount);
  }

  dispatchPointerMove(x: number, y: number): void {
    dispatchTextInputPointerMove(this.raw, x, y);
  }

  dispatchWheel(deltaLines: number): void {
    dispatchTextInputWheel(this.raw, deltaLines);
  }

  focus(target: RichText | RichTextRaw): void {
    focusTextInput(this.raw, target instanceof Entity ? target.raw : target);
  }
}
