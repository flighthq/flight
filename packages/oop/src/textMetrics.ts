import type {
  TextLayoutResult as TextLayoutResultRaw,
  TextMetrics as TextMetricsRaw,
} from '@flighthq/textlayout/contract';
import { createTextMetrics, getTextMetrics } from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { TextLayoutResult } from './textLayoutResult.ts';

export class TextMetrics extends Entity {
  declare readonly raw: TextMetricsRaw;

  constructor(raw: TextMetricsRaw = createTextMetrics()) {
    super(raw);
  }

  static create(): TextMetrics {
    return new TextMetrics(createTextMetrics());
  }

  static override from(raw: TextMetricsRaw): TextMetrics {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextMetrics(raw);
    if (wrapper instanceof TextMetrics) return wrapper;
    throw new TypeError('Cannot create TextMetrics: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get numLines(): number {
    return this.raw.numLines;
  }

  set numLines(value: number) {
    this.raw.numLines = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get(layout: TextLayoutResult | Readonly<TextLayoutResultRaw>): this {
    getTextMetrics(this.raw, layout instanceof Entity ? layout.raw : layout);
    return this;
  }
}
