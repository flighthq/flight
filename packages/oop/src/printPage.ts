import type { PrintPage as PrintPageRaw } from '@flighthq/print/contract';
import { createPrintPage, getPrintPageHeight, getPrintPagePixels, getPrintPageWidth } from '@flighthq/print/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class PrintPage extends Entity {
  declare readonly raw: PrintPageRaw;

  constructor(raw: PrintPageRaw) {
    super(raw);
  }

  /** Creates a page from tightly packed, unpremultiplied RGBA8 pixels. */
  static createPrintPage(pixels: ArrayBufferView, width: number, height: number): PrintPage | null {
    const raw = createPrintPage(pixels, width, height);
    return raw === null || raw === undefined ? raw : PrintPage.from(raw);
  }

  static override from(raw: PrintPageRaw): PrintPage {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new PrintPage(raw);
    if (wrapper instanceof PrintPage) return wrapper;
    throw new TypeError('Cannot create PrintPage: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  get pixels(): ArrayBufferView {
    return this.raw.pixels;
  }

  get width(): number {
    return this.raw.width;
  }

  getHeight(): number {
    return getPrintPageHeight(this.raw);
  }

  getPixels(): ArrayBufferView {
    return getPrintPagePixels(this.raw);
  }

  getWidth(): number {
    return getPrintPageWidth(this.raw);
  }
}
