import type { GlyphAntialiasing, GlyphHinting } from '@flighthq/font/contract';
import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { RasterScaleMode } from '@flighthq/scene2d/contract';
import type { TextLabel as TextLabelRaw, TextLabelContentExplanation, TextLabelData } from '@flighthq/text/contract';
import {
  TextLabelKind,
  appendTextLabelString,
  computeTextLabelLocalBoundsRectangle,
  createTextLabel,
  explainTextLabelContent,
  getTextLabelFormat,
  getTextLabelString,
  setTextLabelAutoSize,
  setTextLabelFormat,
  setTextLabelHeight,
  setTextLabelString,
  setTextLabelVerticalAlign,
  setTextLabelWidth,
  setTextLabelWrappedTrailingWhitespace,
} from '@flighthq/text/contract';
import type { TextFormat as TextFormatRaw } from '@flighthq/textformat/contract';
import type { TextAutoSize, TextVerticalAlign, TextWrappedTrailingWhitespace } from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';
import { TextFormat } from './textFormat.ts';

export class TextLabel extends Node2D {
  static {
    registerEntityClass(TextLabelKind, TextLabel);
  }

  declare readonly raw: TextLabelRaw;

  constructor(raw: TextLabelRaw = createTextLabel()) {
    super(raw);
  }

  static override create(): TextLabel {
    return new TextLabel(createTextLabel());
  }

  static override from(raw: TextLabelRaw): TextLabel {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof TextLabel
        ? (new Class(raw) as TextLabel)
        : new TextLabel(raw);
    }
    if (wrapper instanceof TextLabel) return wrapper;
    throw new TypeError('Cannot create TextLabel: the entity already has a different wrapper');
  }

  get antialiasing(): GlyphAntialiasing {
    return this.raw.data.antialiasing;
  }

  set antialiasing(value: GlyphAntialiasing) {
    this.raw.data.antialiasing = value;
  }

  get autoSize(): TextAutoSize {
    return this.raw.data.autoSize;
  }

  set autoSize(value: TextAutoSize) {
    setTextLabelAutoSize(this.raw, value);
  }

  override get data(): TextLabelData {
    return this.raw.data;
  }

  override set data(value: TextLabelData) {
    this.raw.data = value;
  }

  get format(): Readonly<TextFormat> {
    return TextFormat.from(getTextLabelFormat(this.raw));
  }

  set format(value: TextFormat | TextFormatRaw) {
    setTextLabelFormat(this.raw, value instanceof Entity ? value.raw : value);
  }

  get fractionalPositioning(): boolean {
    return this.raw.data.fractionalPositioning;
  }

  set fractionalPositioning(value: boolean) {
    this.raw.data.fractionalPositioning = value;
  }

  get hinting(): GlyphHinting {
    return this.raw.data.hinting;
  }

  set hinting(value: GlyphHinting) {
    this.raw.data.hinting = value;
  }

  get rasterScale(): number {
    return this.raw.data.rasterScale;
  }

  set rasterScale(value: number) {
    this.raw.data.rasterScale = value;
  }

  get rasterScaleMode(): RasterScaleMode {
    return this.raw.data.rasterScaleMode;
  }

  set rasterScaleMode(value: RasterScaleMode) {
    this.raw.data.rasterScaleMode = value;
  }

  get smoothing(): boolean {
    return this.raw.data.smoothing;
  }

  set smoothing(value: boolean) {
    this.raw.data.smoothing = value;
  }

  get string(): string {
    return getTextLabelString(this.raw);
  }

  set string(value: string) {
    setTextLabelString(this.raw, value);
  }

  get text(): string {
    return this.raw.data.text;
  }

  set text(value: string) {
    this.raw.data.text = value;
  }

  get textFormat(): TextFormat {
    const raw = this.raw.data.textFormat;
    return TextFormat.from(raw);
  }

  set textFormat(value: TextFormat | TextFormatRaw) {
    this.raw.data.textFormat = value instanceof Entity ? value.raw : value;
  }

  get verticalAlign(): TextVerticalAlign {
    return this.raw.data.verticalAlign;
  }

  set verticalAlign(value: TextVerticalAlign) {
    setTextLabelVerticalAlign(this.raw, value);
  }

  get wrappedTrailingWhitespace(): TextWrappedTrailingWhitespace {
    return this.raw.data.wrappedTrailingWhitespace;
  }

  set wrappedTrailingWhitespace(value: TextWrappedTrailingWhitespace) {
    setTextLabelWrappedTrailingWhitespace(this.raw, value);
  }

  appendString(value: string): void {
    appendTextLabelString(this.raw, value);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeTextLabelLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  explainContent(): TextLabelContentExplanation {
    return explainTextLabelContent(this.raw);
  }

  setTextLabelHeight(value: number): void {
    setTextLabelHeight(this.raw, value);
  }

  setTextLabelWidth(value: number): void {
    setTextLabelWidth(this.raw, value);
  }
}
