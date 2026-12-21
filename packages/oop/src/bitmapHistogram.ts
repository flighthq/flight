import type {
  BitmapHistogram as BitmapHistogramRaw,
  BitmapRegion as BitmapRegionRaw,
  ImageChannel,
} from '@flighthq/bitmap/contract';
import { getBitmapHistogram, getBitmapHistogramBin } from '@flighthq/bitmap/contract';

import type { BitmapRegion } from './bitmapRegion.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class BitmapHistogram extends Entity {
  declare readonly raw: BitmapHistogramRaw;

  constructor(raw: BitmapHistogramRaw) {
    super(raw);
  }

  static override from(raw: BitmapHistogramRaw): BitmapHistogram {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new BitmapHistogram(raw);
    if (wrapper instanceof BitmapHistogram) return wrapper;
    throw new TypeError('Cannot create BitmapHistogram: the entity already has a different wrapper');
  }

  /**
   * Counts how many pixels in the `source` region fall into each 0..255 value,
   * per channel, and returns four 256-entry arrays. Region pixels outside the
   * bitmap are skipped; an empty region yields all-zero bins.
   *
   * Allocates the result arrays; this is an analysis query, not a hot-path pass.
   */
  static get(source: BitmapRegion | Readonly<BitmapRegionRaw>): BitmapHistogram {
    return BitmapHistogram.from(getBitmapHistogram(source instanceof Entity ? source.raw : source));
  }

  get alpha(): number[] {
    return this.raw.alpha;
  }

  set alpha(value: number[]) {
    this.raw.alpha = value;
  }

  get blue(): number[] {
    return this.raw.blue;
  }

  set blue(value: number[]) {
    this.raw.blue = value;
  }

  get green(): number[] {
    return this.raw.green;
  }

  set green(value: number[]) {
    this.raw.green = value;
  }

  get red(): number[] {
    return this.raw.red;
  }

  set red(value: number[]) {
    this.raw.red = value;
  }

  /** Reads one logical channel's bin. Missing bins and indices outside 0..255 return zero. */
  getBin(channel: ImageChannel, index: number): number {
    return getBitmapHistogramBin(this.raw, channel, index);
  }
}
