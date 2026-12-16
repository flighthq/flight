import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { NativeText as NativeTextRaw, NativeTextData, NativeTextStyle } from '@flighthq/text/contract';
import {
  NativeTextKind,
  computeNativeTextLocalBoundsRectangle,
  createNativeText,
  getNativeTextMeasuredHeight,
  getNativeTextMeasuredWidth,
  getNativeTextString,
  getNativeTextStyle,
  patchNativeTextStyle,
  setNativeTextAutoSize,
  setNativeTextHeight,
  setNativeTextString,
  setNativeTextStyle,
  setNativeTextVerticalAlign,
  setNativeTextWidth,
} from '@flighthq/text/contract';
import type { TextAutoSize, TextVerticalAlign } from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import type { Rectangle } from './rectangle.ts';

export class NativeText extends Node2D {
  static {
    registerEntityClass(NativeTextKind, NativeText);
  }

  declare readonly raw: NativeTextRaw;

  constructor(raw: NativeTextRaw = createNativeText()) {
    super(raw);
  }

  static override create(): NativeText {
    return new NativeText(createNativeText());
  }

  static override from(raw: NativeTextRaw): NativeText {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof NativeText
        ? (new Class(raw) as NativeText)
        : new NativeText(raw);
    }
    if (wrapper instanceof NativeText) return wrapper;
    throw new TypeError('Cannot create NativeText: the entity already has a different wrapper');
  }

  get autoSize(): TextAutoSize {
    return this.raw.data.autoSize;
  }

  set autoSize(value: TextAutoSize) {
    setNativeTextAutoSize(this.raw, value);
  }

  override get data(): NativeTextData {
    return this.raw.data;
  }

  override set data(value: NativeTextData) {
    this.raw.data = value;
  }

  get measuredHeight(): number {
    return getNativeTextMeasuredHeight(this.raw);
  }

  get measuredWidth(): number {
    return getNativeTextMeasuredWidth(this.raw);
  }

  get string(): string {
    return getNativeTextString(this.raw);
  }

  set string(value: string) {
    setNativeTextString(this.raw, value);
  }

  get style(): NativeTextStyle {
    return this.raw.data.style;
  }

  set style(value: NativeTextStyle) {
    setNativeTextStyle(this.raw, value);
  }

  get text(): string {
    return this.raw.data.text;
  }

  set text(value: string) {
    this.raw.data.text = value;
  }

  get verticalAlign(): TextVerticalAlign {
    return this.raw.data.verticalAlign;
  }

  set verticalAlign(value: TextVerticalAlign) {
    setNativeTextVerticalAlign(this.raw, value);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeNativeTextLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  getStyle(): Readonly<NativeTextStyle> {
    return getNativeTextStyle(this.raw);
  }

  patchStyle(patch: Readonly<Partial<NativeTextStyle>>): void {
    patchNativeTextStyle(this.raw, patch);
  }

  setNativeTextHeight(value: number): void {
    setNativeTextHeight(this.raw, value);
  }

  setNativeTextWidth(value: number): void {
    setNativeTextWidth(this.raw, value);
  }
}
