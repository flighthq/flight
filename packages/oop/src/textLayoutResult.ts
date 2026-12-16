import type {
  TextLayoutGroup as TextLayoutGroupRaw,
  TextLayoutParams,
  TextLayoutResult as TextLayoutResultRaw,
  TextLineMetrics,
} from '@flighthq/textlayout/contract';
import {
  computeRichTextCharIndexAtPoint,
  computeRichTextLineMetrics,
  computeTextLayout,
  createTextLayoutResult,
  getRichTextLineIndexAtPoint,
  getRichTextLineIndexOfChar,
  getRichTextLineLength,
  getRichTextLineOffset,
  getRichTextLinkAtPoint,
  isTextLayoutTruncated,
} from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextLayoutResult extends Entity {
  declare readonly raw: TextLayoutResultRaw;

  constructor(raw: TextLayoutResultRaw = createTextLayoutResult()) {
    super(raw);
  }

  static create(): TextLayoutResult {
    return new TextLayoutResult(createTextLayoutResult());
  }

  static override from(raw: TextLayoutResultRaw): TextLayoutResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextLayoutResult(raw);
    if (wrapper instanceof TextLayoutResult) return wrapper;
    throw new TypeError('Cannot create TextLayoutResult: the entity already has a different wrapper');
  }

  get groups(): TextLayoutGroupRaw[] {
    return this.raw.groups;
  }

  set groups(value: TextLayoutGroupRaw[]) {
    this.raw.groups = value;
  }

  get lineAscents(): number[] {
    return this.raw.lineAscents;
  }

  set lineAscents(value: number[]) {
    this.raw.lineAscents = value;
  }

  get lineDescents(): number[] {
    return this.raw.lineDescents;
  }

  set lineDescents(value: number[]) {
    this.raw.lineDescents = value;
  }

  get lineHeights(): number[] {
    return this.raw.lineHeights;
  }

  set lineHeights(value: number[]) {
    this.raw.lineHeights = value;
  }

  get lineLeadings(): number[] {
    return this.raw.lineLeadings;
  }

  set lineLeadings(value: number[]) {
    this.raw.lineLeadings = value;
  }

  get lineWidths(): number[] {
    return this.raw.lineWidths;
  }

  set lineWidths(value: number[]) {
    this.raw.lineWidths = value;
  }

  get numLines(): number {
    return this.raw.numLines;
  }

  set numLines(value: number) {
    this.raw.numLines = value;
  }

  get textHeight(): number {
    return this.raw.textHeight;
  }

  set textHeight(value: number) {
    this.raw.textHeight = value;
  }

  get textWidth(): number {
    return this.raw.textWidth;
  }

  set textWidth(value: number) {
    this.raw.textWidth = value;
  }

  compute(params: TextLayoutParams): this {
    computeTextLayout(this.raw, params);
    return this;
  }

  computeRichCharIndexAtPoint(x: number, y: number): number {
    return computeRichTextCharIndexAtPoint(this.raw, x, y);
  }

  computeRichLineMetrics(lineIndex: number): TextLineMetrics | null {
    return computeRichTextLineMetrics(this.raw, lineIndex);
  }

  getRichLineIndexAtPoint(y: number): number {
    return getRichTextLineIndexAtPoint(this.raw, y);
  }

  getRichLineIndexOfChar(charIndex: number): number {
    return getRichTextLineIndexOfChar(this.raw, charIndex);
  }

  getRichLineLength(lineIndex: number): number {
    return getRichTextLineLength(this.raw, lineIndex);
  }

  getRichLineOffset(lineIndex: number): number {
    return getRichTextLineOffset(this.raw, lineIndex);
  }

  getRichLinkAtPoint(x: number, y: number): string | null {
    return getRichTextLinkAtPoint(this.raw, x, y);
  }

  isTruncated(params: Readonly<TextLayoutParams>): boolean {
    return isTextLayoutTruncated(this.raw, params);
  }
}
