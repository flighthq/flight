import type {
  FontVariation,
  TextFormat as TextFormatRaw,
  TextFormatAlign,
  TextFormatListMarker,
} from '@flighthq/textformat/contract';
import {
  getTextFormatAscent,
  getTextFormatDescent,
  getTextFormatHeight,
  getTextFormatLeading,
  mergeTextFormat,
} from '@flighthq/textformat/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextFormat extends Entity {
  declare readonly raw: TextFormatRaw;

  constructor(raw: TextFormatRaw) {
    super(raw);
  }

  static override from(raw: TextFormatRaw): TextFormat {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextFormat(raw);
    if (wrapper instanceof TextFormat) return wrapper;
    throw new TypeError('Cannot create TextFormat: the entity already has a different wrapper');
  }

  get align(): TextFormatAlign | undefined {
    return this.raw.align;
  }

  set align(value: TextFormatAlign | undefined) {
    this.raw.align = value;
  }

  get ascent(): number {
    return getTextFormatAscent(this.raw);
  }

  get blockIndent(): number | undefined {
    return this.raw.blockIndent;
  }

  set blockIndent(value: number | undefined) {
    this.raw.blockIndent = value;
  }

  get bold(): boolean | undefined {
    return this.raw.bold;
  }

  set bold(value: boolean | undefined) {
    this.raw.bold = value;
  }

  get bullet(): boolean | undefined {
    return this.raw.bullet;
  }

  set bullet(value: boolean | undefined) {
    this.raw.bullet = value;
  }

  get color(): number | undefined {
    return this.raw.color;
  }

  set color(value: number | undefined) {
    this.raw.color = value;
  }

  get descent(): number {
    return getTextFormatDescent(this.raw);
  }

  get font(): string | undefined {
    return this.raw.font;
  }

  set font(value: string | undefined) {
    this.raw.font = value;
  }

  get height(): number {
    return getTextFormatHeight(this.raw);
  }

  get indent(): number | undefined {
    return this.raw.indent;
  }

  set indent(value: number | undefined) {
    this.raw.indent = value;
  }

  get italic(): boolean | undefined {
    return this.raw.italic;
  }

  set italic(value: boolean | undefined) {
    this.raw.italic = value;
  }

  get kerning(): boolean | undefined {
    return this.raw.kerning;
  }

  set kerning(value: boolean | undefined) {
    this.raw.kerning = value;
  }

  get leading(): number | undefined {
    return this.raw.leading;
  }

  set leading(value: number | undefined) {
    this.raw.leading = value;
  }

  get leftMargin(): number | undefined {
    return this.raw.leftMargin;
  }

  set leftMargin(value: number | undefined) {
    this.raw.leftMargin = value;
  }

  get letterSpacing(): number | undefined {
    return this.raw.letterSpacing;
  }

  set letterSpacing(value: number | undefined) {
    this.raw.letterSpacing = value;
  }

  get listMarker(): TextFormatListMarker | undefined {
    return this.raw.listMarker;
  }

  set listMarker(value: TextFormatListMarker | undefined) {
    this.raw.listMarker = value;
  }

  get rightMargin(): number | undefined {
    return this.raw.rightMargin;
  }

  set rightMargin(value: number | undefined) {
    this.raw.rightMargin = value;
  }

  get size(): number | undefined {
    return this.raw.size;
  }

  set size(value: number | undefined) {
    this.raw.size = value;
  }

  get strikethrough(): boolean | undefined {
    return this.raw.strikethrough;
  }

  set strikethrough(value: boolean | undefined) {
    this.raw.strikethrough = value;
  }

  get tabStops(): number[] | undefined {
    return this.raw.tabStops;
  }

  set tabStops(value: number[] | undefined) {
    this.raw.tabStops = value;
  }

  get target(): string | undefined {
    return this.raw.target;
  }

  set target(value: string | undefined) {
    this.raw.target = value;
  }

  get underline(): boolean | undefined {
    return this.raw.underline;
  }

  set underline(value: boolean | undefined) {
    this.raw.underline = value;
  }

  get url(): string | undefined {
    return this.raw.url;
  }

  set url(value: string | undefined) {
    this.raw.url = value;
  }

  get variations(): Readonly<FontVariation[]> | undefined {
    return this.raw.variations;
  }

  set variations(value: Readonly<FontVariation[]> | undefined) {
    this.raw.variations = value;
  }

  getLeading(): number {
    return getTextFormatLeading(this.raw);
  }

  merge(override: TextFormat | Readonly<TextFormatRaw>): TextFormat {
    return TextFormat.from(mergeTextFormat(this.raw, override instanceof Entity ? override.raw : override));
  }
}
