import type { TextFormat as TextFormatRaw, TextFormatRange as TextFormatRangeRaw } from '@flighthq/textformat/contract';
import { createTextFormatRange } from '@flighthq/textformat/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { TextFormat } from './textFormat.ts';

export class TextFormatRange extends Entity {
  declare readonly raw: TextFormatRangeRaw;

  constructor(raw: TextFormatRangeRaw) {
    super(raw);
  }

  /**
   * Mechanically relocated from textlayout/textFormatRange.ts to its approved D8 type owner.
   */
  static create(format: TextFormat | TextFormatRaw, start: number, end: number): TextFormatRange {
    return new TextFormatRange(createTextFormatRange(format instanceof Entity ? format.raw : format, start, end));
  }

  static override from(raw: TextFormatRangeRaw): TextFormatRange {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextFormatRange(raw);
    if (wrapper instanceof TextFormatRange) return wrapper;
    throw new TypeError('Cannot create TextFormatRange: the entity already has a different wrapper');
  }

  get end(): number {
    return this.raw.end;
  }

  set end(value: number) {
    this.raw.end = value;
  }

  get format(): TextFormat {
    const raw = this.raw.format;
    return TextFormat.from(raw);
  }

  set format(value: TextFormat | TextFormatRaw) {
    this.raw.format = value instanceof Entity ? value.raw : value;
  }

  get start(): number {
    return this.raw.start;
  }

  set start(value: number) {
    this.raw.start = value;
  }
}
