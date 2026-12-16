import type {
  BitmapText as BitmapTextRaw,
  BitmapTextAlign,
  BitmapTextData,
  BitmapTextOptions,
  BitmapTextPage,
} from '@flighthq/bitmaptext/contract';
import {
  BitmapTextKind,
  computeBitmapTextLocalBoundsRectangle,
  createBitmapText,
  getBitmapTextBounds,
  getBitmapTextLineCount,
  getBitmapTextPages,
  isBitmapTextGlyphLayoutStale,
  isBitmapTextTruncated,
  refreshBitmapTextGlyphLayout,
  reserveBitmapText,
  setBitmapTextAlign,
  setBitmapTextEllipsis,
  setBitmapTextGlyphSource,
  setBitmapTextLetterSpacing,
  setBitmapTextLineHeight,
  setBitmapTextMaxLines,
  setBitmapTextText,
  setBitmapTextWrapWidth,
  updateBitmapText,
} from '@flighthq/bitmaptext/contract';
import type { Rectangle as RectangleRaw } from '@flighthq/geometry/contract';
import type { GlyphSource } from '@flighthq/glyphatlas/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Node2D } from './node2D.ts';
import { Rectangle } from './rectangle.ts';

export class BitmapText extends Node2D {
  static {
    registerEntityClass(BitmapTextKind, BitmapText);
  }

  declare readonly raw: BitmapTextRaw;

  constructor(raw: BitmapTextRaw) {
    super(raw);
  }

  static createBitmapText(glyphSource: GlyphSource | null, options?: Readonly<BitmapTextOptions>): BitmapText {
    return new BitmapText(createBitmapText(glyphSource, options));
  }

  static override from(raw: BitmapTextRaw): BitmapText {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof BitmapText
        ? (new Class(raw) as BitmapText)
        : new BitmapText(raw);
    }
    if (wrapper instanceof BitmapText) return wrapper;
    throw new TypeError('Cannot create BitmapText: the entity already has a different wrapper');
  }

  get align(): BitmapTextAlign {
    return this.raw.data.align;
  }

  set align(align: BitmapTextAlign) {
    setBitmapTextAlign(this.raw, align);
  }

  get bounds(): Rectangle {
    return Rectangle.from(getBitmapTextBounds(this.raw));
  }

  override get data(): BitmapTextData {
    return this.raw.data;
  }

  override set data(value: BitmapTextData) {
    this.raw.data = value;
  }

  get ellipsis(): string {
    return this.raw.data.ellipsis;
  }

  set ellipsis(ellipsis: string) {
    setBitmapTextEllipsis(this.raw, ellipsis);
  }

  get glyphSource(): GlyphSource | null {
    return this.raw.data.glyphSource;
  }

  set glyphSource(glyphSource: GlyphSource | null) {
    setBitmapTextGlyphSource(this.raw, glyphSource);
  }

  get letterSpacing(): number {
    return this.raw.data.letterSpacing;
  }

  set letterSpacing(letterSpacing: number) {
    setBitmapTextLetterSpacing(this.raw, letterSpacing);
  }

  get lineCount(): number {
    return getBitmapTextLineCount(this.raw);
  }

  get lineHeight(): number {
    return this.raw.data.lineHeight;
  }

  set lineHeight(lineHeight: number) {
    setBitmapTextLineHeight(this.raw, lineHeight);
  }

  get maxLines(): number | null {
    return this.raw.data.maxLines;
  }

  set maxLines(maxLines: number | null) {
    setBitmapTextMaxLines(this.raw, maxLines);
  }

  get pages(): readonly BitmapTextPage[] {
    return getBitmapTextPages(this.raw);
  }

  get text(): string {
    return this.raw.data.text;
  }

  set text(text: string) {
    setBitmapTextText(this.raw, text);
  }

  get wrapWidth(): number | null {
    return this.raw.data.wrapWidth;
  }

  set wrapWidth(wrapWidth: number | null) {
    setBitmapTextWrapWidth(this.raw, wrapWidth);
  }

  computeLocalBoundsRectangle(out: Rectangle | RectangleRaw): void {
    computeBitmapTextLocalBoundsRectangle(out instanceof Entity ? out.raw : out, this.raw);
  }

  isGlyphLayoutStale(): boolean {
    return isBitmapTextGlyphLayoutStale(this.raw);
  }

  isTruncated(): boolean {
    return isBitmapTextTruncated(this.raw);
  }

  refreshGlyphLayout(): boolean {
    return refreshBitmapTextGlyphLayout(this.raw);
  }

  reserve(glyphCapacity: number): void {
    reserveBitmapText(this.raw, glyphCapacity);
  }

  update(): void {
    updateBitmapText(this.raw);
  }
}
