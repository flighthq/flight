import type { ColorLut as ColorLutRaw, ColorLutCache as ColorLutCacheRaw } from '@flighthq/adjustments/contract';
import { createColorLutCache } from '@flighthq/adjustments/contract';

import { ColorLut } from './colorLut.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class ColorLutCache extends Entity {
  declare readonly raw: ColorLutCacheRaw;

  constructor(raw: ColorLutCacheRaw = createColorLutCache()) {
    super(raw);
  }

  static create(): ColorLutCache {
    return new ColorLutCache(createColorLutCache());
  }

  static override from(raw: ColorLutCacheRaw): ColorLutCache {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new ColorLutCache(raw);
    if (wrapper instanceof ColorLutCache) return wrapper;
    throw new TypeError('Cannot create ColorLutCache: the entity already has a different wrapper');
  }

  get lut(): ColorLut | null {
    const raw = this.raw.lut;
    return raw === null || raw === undefined ? raw : ColorLut.from(raw);
  }

  set lut(value: ColorLut | ColorLutRaw | null) {
    this.raw.lut = value instanceof Entity ? value.raw : value;
  }

  get signature(): string | null {
    return this.raw.signature;
  }

  set signature(value: string | null) {
    this.raw.signature = value;
  }
}
