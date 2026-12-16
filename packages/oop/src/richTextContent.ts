import type { TextFormatRange as TextFormatRangeRaw } from '@flighthq/textformat/contract';
import type { RichTextContent as RichTextContentRaw } from '@flighthq/textlayout/contract';
import { createRichTextContent } from '@flighthq/textlayout/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RichTextContent extends Entity {
  declare readonly raw: RichTextContentRaw;

  constructor(raw: RichTextContentRaw = createRichTextContent()) {
    super(raw);
  }

  static create(): RichTextContent {
    return new RichTextContent(createRichTextContent());
  }

  static override from(raw: RichTextContentRaw): RichTextContent {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RichTextContent(raw);
    if (wrapper instanceof RichTextContent) return wrapper;
    throw new TypeError('Cannot create RichTextContent: the entity already has a different wrapper');
  }

  get formatRanges(): TextFormatRangeRaw[] {
    return this.raw.formatRanges;
  }

  set formatRanges(value: TextFormatRangeRaw[]) {
    this.raw.formatRanges = value;
  }

  get text(): string {
    return this.raw.text;
  }

  set text(value: string) {
    this.raw.text = value;
  }
}
