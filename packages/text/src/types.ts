import type { EntityRaw } from '@flighthq/entity/contract';
import type { GlyphAntialiasing, GlyphHinting } from '@flighthq/font/contract';
import type { Node2D, Node2DData, Node2DRuntime, RasterScaleMode } from '@flighthq/scene2d/contract';
import type { Signal } from '@flighthq/signals/contract';
import type { TextFormat, TextFormatAlign, TextFormatRangeRaw as TextFormatRange } from '@flighthq/textformat/contract';
import type {
  RichTextContent,
  TextAutoSize,
  TextLayoutParams,
  TextLayoutResult,
  TextMeasureFunction,
  TextVerticalAlign,
  TextWrappedTrailingWhitespace,
} from '@flighthq/textlayout/contract';

// The text node's own rasterization: antialiasing, hinting and fractionalPositioning shape the glyphs,
// and smoothing samples the rasterized text when it is drawn, independently of a renderer's smoothing
// default. Under rasterScaleMode 'display' the text rasterizes at the display's pixel ratio and again
// when that changes; under 'fixed' it rasterizes once at rasterScale device pixels per unit and the
// node transform stretches it.
export interface TextLabelData extends Node2DData {
  antialiasing: GlyphAntialiasing;
  autoSize: TextAutoSize;
  fractionalPositioning: boolean;
  height: number;
  hinting: GlyphHinting;
  rasterScale: number;
  rasterScaleMode: RasterScaleMode;
  smoothing: boolean;
  text: string;
  textFormat: TextFormat;
  verticalAlign: TextVerticalAlign;
  width: number;
  // What spaces at an automatic wrap do: hang past the wrap edge (the default) or stay on the line.
  // A line ended by an explicit break is unaffected. A plain label never wraps automatically today,
  // so on it the option reaches layout without changing what it draws.
  wrappedTrailingWhitespace: TextWrappedTrailingWhitespace;
}

export interface TextLabelRuntime extends Node2DRuntime {
  buildTextLayoutParams: (source: Readonly<TextLabel>, measure: TextMeasureFunction) => TextLayoutParams;
  textLayout: TextLayoutResult | null;
  textLayoutUsingContentId: number;
  textLayoutUsingText: string | null;
}

export interface TextLabel extends Node2D {
  data: TextLabelData;
}

export const TextLabelKind = 'TextLabel';

export interface NativeTextStyle {
  align?: TextFormatAlign;
  bold?: boolean;
  color?: number;
  font?: string;
  italic?: boolean;
  leading?: number;
  size?: number;
}

export interface NativeTextData extends Node2DData {
  autoSize: TextAutoSize;
  height: number;
  style: NativeTextStyle;
  text: string;
  verticalAlign: TextVerticalAlign;
  width: number;
}

export interface NativeTextRuntime extends Node2DRuntime {
  element: HTMLElement | null;
  measuredHeight: number;
  measuredWidth: number;
}

export interface NativeText extends Node2D {
  data: NativeTextData;
}

export const NativeTextKind = 'NativeText';

export interface TextInputHistoryEntry {
  caretIndexAfter: number;
  caretIndexBefore: number;
  mergeKind: string | null;
  selectionIndexAfter: number;
  selectionIndexBefore: number;
  textAfter: string;
  textBefore: string;
}

export interface TextInputState {
  alwaysShowSelection: boolean;
  caretColor: number;
  caretIndex: number;
  caretWidth: number;
  desiredCaretX: number;
  displayAsPassword: boolean;
  focused: boolean;
  history: TextInputHistoryEntry[];
  historyIndex: number;
  historyLimit: number;
  passwordCharacter: string;
  restrict: string;
  selectionAlpha: number;
  selectionColor: number;
  selectionIndex: number;
}

export interface TextInputOptions {
  alwaysShowSelection?: boolean;
  caretColor?: number;
  caretWidth?: number;
  displayAsPassword?: boolean;
  historyLimit?: number;
  passwordCharacter?: string;
  restrict?: string;
  selectionAlpha?: number;
  selectionColor?: number;
}

export interface TextFieldChangeEvent {
  previousText: string;
  text: string;
}

export interface TextFieldLinkEvent {
  url: string;
  x: number;
  y: number;
}

export interface TextFieldScrollEvent {
  previousScrollH: number;
  previousScrollV: number;
  scrollH: number;
  scrollV: number;
}

// Which text-format properties a 2D canvas context applies. An engine without `letterSpacing` or
// `fontKerning` on its context silently ignores the assignment.
export interface CanvasTextFormatSupport {
  fontKerning: boolean;
  letterSpacing: boolean;
}

export interface TextFieldSignals extends EntityRaw {
  onTextFieldChange: Signal<Readonly<TextFieldChangeEvent>>;
  onTextFieldLink: Signal<Readonly<TextFieldLinkEvent>>;
  onTextFieldScroll: Signal<Readonly<TextFieldScrollEvent>>;
}

export interface RichTextData extends TextLabelData {
  background: boolean;
  backgroundColor: number;
  border: boolean;
  borderColor: number;
  condenseWhite: boolean;
  defaultTextFormat: TextFormat;
  maxChars: number;
  mouseWheelEnabled: boolean;
  multiline: boolean;
  scrollH: number;
  scrollV: number;
  selectable: boolean;
  textColor: number;
  textFormatRanges: TextFormatRange[];
  wordWrap: boolean;
}

export interface RichTextRuntime extends TextLabelRuntime {
  input: TextInputState | null;
  richTextContent: RichTextContent | undefined;
  selectionBeginIndex: number;
  selectionEndIndex: number;
  textFieldSignals: TextFieldSignals | null;
}

export interface RichText extends TextLabel {
  data: RichTextData;
}

export const RichTextKind = 'RichText';

export interface TextLabelContentExplanation {
  agreement: boolean;
  liveString: string;
  rasterizedString: string | null;
  revision: number;
}
