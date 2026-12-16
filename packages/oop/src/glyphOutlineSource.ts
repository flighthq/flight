import type {
  GlyphOutlineSource as GlyphOutlineSourceRaw,
  HostGlyphRasterizerCapability,
} from '@flighthq/font/contract';
import {
  allocateGlyphRasterizerBackendFromGlyphOutlineSource,
  allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource,
} from '@flighthq/font/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class GlyphOutlineSource extends Entity {
  declare readonly raw: GlyphOutlineSourceRaw;

  constructor(raw: GlyphOutlineSourceRaw) {
    super(raw);
  }

  static override from(raw: GlyphOutlineSourceRaw): GlyphOutlineSource {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlyphOutlineSource(raw);
    if (wrapper instanceof GlyphOutlineSource) return wrapper;
    throw new TypeError('Cannot create GlyphOutlineSource: the entity already has a different wrapper');
  }

  get getGlyphOutline(): GlyphOutlineSourceRaw['getGlyphOutline'] {
    return this.raw.getGlyphOutline;
  }

  get getGlyphOutlineAdvance(): GlyphOutlineSourceRaw['getGlyphOutlineAdvance'] {
    return this.raw.getGlyphOutlineAdvance;
  }

  get getGlyphOutlineIndexForCodePoint(): GlyphOutlineSourceRaw['getGlyphOutlineIndexForCodePoint'] {
    return this.raw.getGlyphOutlineIndexForCodePoint;
  }

  get getGlyphOutlineMetrics(): GlyphOutlineSourceRaw['getGlyphOutlineMetrics'] {
    return this.raw.getGlyphOutlineMetrics;
  }

  allocateGlyphRasterizerBackendFrom(): HostGlyphRasterizerCapability {
    return allocateGlyphRasterizerBackendFromGlyphOutlineSource(this.raw);
  }

  allocateHintedGlyphRasterizerBackendFrom(): HostGlyphRasterizerCapability {
    return allocateHintedGlyphRasterizerBackendFromGlyphOutlineSource(this.raw);
  }
}
