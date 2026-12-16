import type { TextFormat as TextFormatRaw } from '@flighthq/textformat/contract';
import type { TextLayoutGroup as TextLayoutGroupRaw } from '@flighthq/textlayout/contract';
import { createTextLayoutGroup } from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { TextFormat } from './textFormat.ts';

export class TextLayoutGroup extends Entity {
  declare readonly raw: TextLayoutGroupRaw;

  constructor(raw: TextLayoutGroupRaw) {
    super(raw);
  }

  static create(format: TextFormat | TextFormatRaw, startIndex?: number, endIndex?: number): TextLayoutGroup {
    return new TextLayoutGroup(
      createTextLayoutGroup(format instanceof Entity ? format.raw : format, startIndex, endIndex),
    );
  }

  static override from(raw: TextLayoutGroupRaw): TextLayoutGroup {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextLayoutGroup(raw);
    if (wrapper instanceof TextLayoutGroup) return wrapper;
    throw new TypeError('Cannot create TextLayoutGroup: the entity already has a different wrapper');
  }

  get ascent(): number {
    return this.raw.ascent;
  }

  set ascent(value: number) {
    this.raw.ascent = value;
  }

  get descent(): number {
    return this.raw.descent;
  }

  set descent(value: number) {
    this.raw.descent = value;
  }

  get endIndex(): number {
    return this.raw.endIndex;
  }

  set endIndex(value: number) {
    this.raw.endIndex = value;
  }

  get format(): TextFormat {
    const raw = this.raw.format;
    return TextFormat.from(raw);
  }

  set format(value: TextFormat | TextFormatRaw) {
    this.raw.format = value instanceof Entity ? value.raw : value;
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get leading(): number {
    return this.raw.leading;
  }

  set leading(value: number) {
    this.raw.leading = value;
  }

  get lineIndex(): number {
    return this.raw.lineIndex;
  }

  set lineIndex(value: number) {
    this.raw.lineIndex = value;
  }

  get offsetX(): number {
    return this.raw.offsetX;
  }

  set offsetX(value: number) {
    this.raw.offsetX = value;
  }

  get offsetY(): number {
    return this.raw.offsetY;
  }

  set offsetY(value: number) {
    this.raw.offsetY = value;
  }

  get positions(): number[] {
    return this.raw.positions;
  }

  set positions(value: number[]) {
    this.raw.positions = value;
  }

  get startIndex(): number {
    return this.raw.startIndex;
  }

  set startIndex(value: number) {
    this.raw.startIndex = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }
}
