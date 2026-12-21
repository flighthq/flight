import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { RichText as RichTextRaw, RichTextData } from '@flighthq/text/contract';
import {
  RichTextKind,
  appendRichTextString,
  buildRichTextLayoutParams,
  clearRichTextFormatRanges,
  computeRichTextLocalBoundsRectangle,
  createRichText,
  dispatchRichTextLinkAtPoint,
  dispatchRichTextWheel,
  getRichTextBottomScrollV,
  getRichTextCharIndexAtPoint,
  getRichTextDefaultTextFormat,
  getRichTextFormatRangeAt,
  getRichTextFormatRangeByIndex,
  getRichTextFormatRangeCount,
  getRichTextFormatRangesIn,
  getRichTextLength,
  getRichTextLineCount,
  getRichTextLineMetrics,
  getRichTextMaxScrollH,
  getRichTextMaxScrollV,
  getRichTextPasswordCharacter,
  getRichTextString,
  getRichTextTextHeight,
  getRichTextTextWidth,
  insertRichTextString,
  removeRichTextFormatRangesIn,
  replaceRichTextString,
  setRichTextBackground,
  setRichTextBackgroundColor,
  setRichTextBorder,
  setRichTextBorderColor,
  setRichTextCondenseWhite,
  setRichTextContent,
  setRichTextDefaultTextFormat,
  setRichTextFormatRange,
  setRichTextHeight,
  setRichTextMaxChars,
  setRichTextMouseWheelEnabled,
  setRichTextMultiline,
  setRichTextScrollH,
  setRichTextScrollV,
  setRichTextSelectable,
  setRichTextString,
  setRichTextTextColor,
  setRichTextVerticalAlign,
  setRichTextWidth,
  setRichTextWordWrap,
  setRichTextWrappedTrailingWhitespace,
} from '@flighthq/text/contract';
import type { TextFormat as TextFormatRaw, TextFormatRange as TextFormatRangeRaw } from '@flighthq/textformat/contract';
import type {
  RichTextContent as RichTextContentRaw,
  TextLayoutParams,
  TextLayoutResult as TextLayoutResultRaw,
  TextLineMetrics,
  TextVerticalAlign,
  TextWrappedTrailingWhitespace,
} from '@flighthq/textlayout/contract';
import type { TextMeasureFunction } from '@flighthq/textshaper/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import type { Rectangle } from './rectangle.ts';
import type { RichTextContent } from './richTextContent.ts';
import { TextFormat } from './textFormat.ts';
import type { TextFormatRange } from './textFormatRange.ts';
import { TextLabel } from './textLabel.ts';
import type { TextLayoutResult } from './textLayoutResult.ts';

export class RichText extends TextLabel {
  static {
    registerEntityClass(RichTextKind, RichText);
  }

  declare readonly raw: RichTextRaw;

  constructor(raw: RichTextRaw = createRichText()) {
    super(raw);
  }

  static override create(): RichText {
    return new RichText(createRichText());
  }

  static override from(raw: RichTextRaw): RichText {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof RichText ? (new Class(raw) as RichText) : new RichText(raw);
    }
    if (wrapper instanceof RichText) return wrapper;
    throw new TypeError('Cannot create RichText: the entity already has a different wrapper');
  }

  get background(): boolean {
    return this.raw.data.background;
  }

  set background(value: boolean) {
    setRichTextBackground(this.raw, value);
  }

  get backgroundColor(): number {
    return this.raw.data.backgroundColor;
  }

  /** Sets the background fill color, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). */
  set backgroundColor(value: number) {
    setRichTextBackgroundColor(this.raw, value);
  }

  get border(): boolean {
    return this.raw.data.border;
  }

  set border(value: boolean) {
    setRichTextBorder(this.raw, value);
  }

  get borderColor(): number {
    return this.raw.data.borderColor;
  }

  /** Sets the border color, a packed 0xRRGGBBAA color (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`). */
  set borderColor(value: number) {
    setRichTextBorderColor(this.raw, value);
  }

  get bottomScrollV(): number {
    return getRichTextBottomScrollV(this.raw);
  }

  get condenseWhite(): boolean {
    return this.raw.data.condenseWhite;
  }

  set condenseWhite(value: boolean) {
    setRichTextCondenseWhite(this.raw, value);
  }

  override get data(): RichTextData {
    return this.raw.data;
  }

  override set data(value: RichTextData) {
    this.raw.data = value;
  }

  get defaultTextFormat(): TextFormat {
    const raw = this.raw.data.defaultTextFormat;
    return TextFormat.from(raw);
  }

  set defaultTextFormat(value: TextFormat | TextFormatRaw) {
    setRichTextDefaultTextFormat(this.raw, value instanceof Entity ? value.raw : value);
  }

  get formatRangeCount(): number {
    return getRichTextFormatRangeCount(this.raw);
  }

  get length(): number {
    return getRichTextLength(this.raw);
  }

  get lineCount(): number {
    return getRichTextLineCount(this.raw);
  }

  get maxChars(): number {
    return this.raw.data.maxChars;
  }

  set maxChars(value: number) {
    setRichTextMaxChars(this.raw, value);
  }

  get maxScrollH(): number {
    return getRichTextMaxScrollH(this.raw);
  }

  get maxScrollV(): number {
    return getRichTextMaxScrollV(this.raw);
  }

  get mouseWheelEnabled(): boolean {
    return this.raw.data.mouseWheelEnabled;
  }

  set mouseWheelEnabled(value: boolean) {
    setRichTextMouseWheelEnabled(this.raw, value);
  }

  get multiline(): boolean {
    return this.raw.data.multiline;
  }

  set multiline(value: boolean) {
    setRichTextMultiline(this.raw, value);
  }

  get passwordCharacter(): string | null {
    return getRichTextPasswordCharacter(this.raw);
  }

  get scrollH(): number {
    return this.raw.data.scrollH;
  }

  set scrollH(value: number) {
    this.raw.data.scrollH = value;
  }

  get scrollV(): number {
    return this.raw.data.scrollV;
  }

  set scrollV(value: number) {
    this.raw.data.scrollV = value;
  }

  get selectable(): boolean {
    return this.raw.data.selectable;
  }

  set selectable(value: boolean) {
    setRichTextSelectable(this.raw, value);
  }

  get textColor(): number {
    return this.raw.data.textColor;
  }

  /**
   * Sets the text color used where no format range sets one, a packed 0xRRGGBBAA color
   * (build one with `packColor` or `packOpaqueColor` from `@flighthq/color`).
   */
  set textColor(value: number) {
    setRichTextTextColor(this.raw, value);
  }

  get textFormatRanges(): TextFormatRangeRaw[] {
    return this.raw.data.textFormatRanges;
  }

  set textFormatRanges(value: TextFormatRangeRaw[]) {
    this.raw.data.textFormatRanges = value;
  }

  get textHeight(): number {
    return getRichTextTextHeight(this.raw);
  }

  get textWidth(): number {
    return getRichTextTextWidth(this.raw);
  }

  get wordWrap(): boolean {
    return this.raw.data.wordWrap;
  }

  set wordWrap(value: boolean) {
    setRichTextWordWrap(this.raw, value);
  }

  override appendString(value: string): void {
    appendRichTextString(this.raw, value);
  }

  buildLayoutParams(measure: TextMeasureFunction): TextLayoutParams {
    return buildRichTextLayoutParams(this.raw, measure);
  }

  clearFormatRanges(): void {
    clearRichTextFormatRanges(this.raw);
  }

  override computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeRichTextLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  dispatchLinkAtPoint(x: number, y: number): string | null {
    return dispatchRichTextLinkAtPoint(this.raw, x, y);
  }

  dispatchWheel(deltaLines: number, layout?: TextLayoutResult | Readonly<TextLayoutResultRaw>): void {
    dispatchRichTextWheel(this.raw, deltaLines, layout instanceof Entity ? layout.raw : layout);
  }

  getCharIndexAtPoint(x: number, y: number): number {
    return getRichTextCharIndexAtPoint(this.raw, x, y);
  }

  getDefaultTextFormat(): Readonly<TextFormat> {
    return TextFormat.from(getRichTextDefaultTextFormat(this.raw));
  }

  getFormatRangeAt(index: number, out: TextFormat | TextFormatRaw): void {
    getRichTextFormatRangeAt(out instanceof Entity ? out.raw : out, this.raw, index);
  }

  getFormatRangeByIndex(i: number, out: TextFormatRange | TextFormatRangeRaw): boolean {
    return getRichTextFormatRangeByIndex(out instanceof Entity ? out.raw : out, this.raw, i);
  }

  getFormatRangesIn(beginIndex: number, endIndex: number, out: TextFormatRangeRaw[]): void {
    getRichTextFormatRangesIn(out, this.raw, beginIndex, endIndex);
  }

  getLineMetrics(lineIndex: number): Readonly<TextLineMetrics> | null {
    return getRichTextLineMetrics(this.raw, lineIndex);
  }

  getRichTextString(): string {
    return getRichTextString(this.raw);
  }

  insertString(index: number, value: string): void {
    insertRichTextString(this.raw, index, value);
  }

  removeFormatRangesIn(begin: number, end: number): void {
    removeRichTextFormatRangesIn(this.raw, begin, end);
  }

  replaceString(beginIndex: number, endIndex: number, value: string): void {
    replaceRichTextString(this.raw, beginIndex, endIndex, value);
  }

  setContent(content: RichTextContent | Readonly<RichTextContentRaw>): void {
    setRichTextContent(this.raw, content instanceof Entity ? content.raw : content);
  }

  setFormatRange(format: TextFormat | TextFormatRaw, start?: number, end?: number): void {
    setRichTextFormatRange(this.raw, format instanceof Entity ? format.raw : format, start, end);
  }

  setRichTextHeight(value: number): void {
    setRichTextHeight(this.raw, value);
  }

  setRichTextString(value: string): void {
    setRichTextString(this.raw, value);
  }

  setRichTextVerticalAlign(value: TextVerticalAlign): void {
    setRichTextVerticalAlign(this.raw, value);
  }

  setRichTextWidth(value: number): void {
    setRichTextWidth(this.raw, value);
  }

  setRichTextWrappedTrailingWhitespace(value: TextWrappedTrailingWhitespace): void {
    setRichTextWrappedTrailingWhitespace(this.raw, value);
  }

  setScrollH(value: number, layout?: TextLayoutResult | Readonly<TextLayoutResultRaw>): void {
    setRichTextScrollH(this.raw, value, layout instanceof Entity ? layout.raw : layout);
  }

  setScrollV(value: number, layout?: TextLayoutResult | Readonly<TextLayoutResultRaw>): void {
    setRichTextScrollV(this.raw, value, layout instanceof Entity ? layout.raw : layout);
  }
}
