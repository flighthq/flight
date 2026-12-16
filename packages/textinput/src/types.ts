// Generated from crates/flight-textinput/src/types.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import type { Entity } from '@flighthq/entity/contract';
import type { InputKeyboardData, InputTextData } from '@flighthq/input/contract';
import type { Signal } from '@flighthq/signals/contract';
import type { RichText } from '@flighthq/text/contract';
import type { TextLayoutResult } from '@flighthq/textlayout/contract';

export type TextInputCopyCallback = (arg0: string) => void;

export type TextInputDisposer = () => void;

export interface HandleTextInputKeyboardOptions {
  clipboardText?: string;
  layout?: TextLayoutResult;
  onCopy?: TextInputCopyCallback;
}

export interface ReplaceTextInputOptions {
  applyInputRules?: boolean;
  mergeKind?: string;
  skipHistory?: boolean;
}

export interface SelectableRichTextManager extends Entity {
  focused: RichText | null;
}

export interface TextInputEditRecord {
  caretIndexAfter: number;
  caretIndexBefore: number;
  mergeKind: string | null;
  selectionIndexAfter: number;
  selectionIndexBefore: number;
  textAfter: string;
  textBefore: string;
}

export interface TextInputManager extends Entity {
  enabled: boolean;
  focused: RichText | null;
}

export interface TextInputSource {
  onKeyDown: Signal<InputKeyboardData>;
  onTextInput: Signal<InputTextData>;
}
