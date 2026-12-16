import type { InputKeyboardData } from '@flighthq/input/contract';
import type { RichText as RichTextRaw } from '@flighthq/text/contract';
import type {
  SelectableRichTextManager as SelectableRichTextManagerRaw,
  TextInputCopyCallback,
} from '@flighthq/textinput/contract';
import {
  blurSelectableRichText,
  createSelectableRichTextManager,
  dispatchSelectableRichTextKeyDown,
  dispatchSelectableRichTextPointerDown,
  dispatchSelectableRichTextPointerMove,
  dispatchSelectableRichTextWheel,
  focusSelectableRichText,
  getSelectableRichTextSelectionText,
} from '@flighthq/textinput/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { RichText } from './richText.ts';

export class SelectableRichTextManager extends Entity {
  declare readonly raw: SelectableRichTextManagerRaw;

  constructor(raw: SelectableRichTextManagerRaw = createSelectableRichTextManager()) {
    super(raw);
  }

  static create(): SelectableRichTextManager {
    return new SelectableRichTextManager(createSelectableRichTextManager());
  }

  static override from(raw: SelectableRichTextManagerRaw): SelectableRichTextManager {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SelectableRichTextManager(raw);
    if (wrapper instanceof SelectableRichTextManager) return wrapper;
    throw new TypeError('Cannot create SelectableRichTextManager: the entity already has a different wrapper');
  }

  get focused(): RichText | null {
    const raw = this.raw.focused;
    return raw === null || raw === undefined ? raw : RichText.from(raw);
  }

  set focused(value: RichText | RichTextRaw | null) {
    this.raw.focused = value instanceof Entity ? value.raw : value;
  }

  get selectionText(): string {
    return getSelectableRichTextSelectionText(this.raw);
  }

  blur(): void {
    blurSelectableRichText(this.raw);
  }

  dispatchKeyDown(data: Readonly<InputKeyboardData>, onCopy?: TextInputCopyCallback): boolean {
    return dispatchSelectableRichTextKeyDown(this.raw, data, onCopy);
  }

  dispatchPointerDown(target: RichText | RichTextRaw, x: number, y: number, extend: boolean): void {
    dispatchSelectableRichTextPointerDown(this.raw, target instanceof Entity ? target.raw : target, x, y, extend);
  }

  dispatchPointerMove(x: number, y: number): void {
    dispatchSelectableRichTextPointerMove(this.raw, x, y);
  }

  dispatchWheel(deltaLines: number): void {
    dispatchSelectableRichTextWheel(this.raw, deltaLines);
  }

  focus(target: RichText | RichTextRaw): void {
    focusSelectableRichText(this.raw, target instanceof Entity ? target.raw : target);
  }
}
