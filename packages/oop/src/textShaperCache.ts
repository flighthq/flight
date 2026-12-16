import type { TextShaperCache as TextShaperCacheRaw } from '@flighthq/textshaper/contract';
import { clearTextShaperCache, createTextShaperCache, disposeTextShaperCache } from '@flighthq/textshaper/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TextShaperCache extends Entity {
  declare readonly raw: TextShaperCacheRaw;

  constructor(raw: TextShaperCacheRaw = createTextShaperCache()) {
    super(raw);
  }

  static create(): TextShaperCache {
    return new TextShaperCache(createTextShaperCache());
  }

  static override from(raw: TextShaperCacheRaw): TextShaperCache {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TextShaperCache(raw);
    if (wrapper instanceof TextShaperCache) return wrapper;
    throw new TypeError('Cannot create TextShaperCache: the entity already has a different wrapper');
  }

  clear(): void {
    clearTextShaperCache(this.raw);
  }

  dispose(): void {
    disposeTextShaperCache(this.raw);
  }
}
