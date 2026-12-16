import type { GlyphAntialiasing, GlyphHinting } from '@flighthq/font/contract';
import type {
  CanvasTextRaster as CanvasTextRasterRaw,
  CanvasTextRasterExplanation as CanvasTextRasterExplanationRaw,
  HostCanvasCapability,
  Surface,
} from '@flighthq/surface/contract';
import { createCanvasTextRaster, explainCanvasTextRaster, setCanvasTextRaster } from '@flighthq/surface/contract';

import type { CanvasTextRasterExplanation } from './canvasTextRasterExplanation.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasTextRaster extends Entity {
  declare readonly raw: CanvasTextRasterRaw;

  constructor(raw: CanvasTextRasterRaw = createCanvasTextRaster()) {
    super(raw);
  }

  static create(): CanvasTextRaster {
    return new CanvasTextRaster(createCanvasTextRaster());
  }

  static override from(raw: CanvasTextRasterRaw): CanvasTextRaster {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasTextRaster(raw);
    if (wrapper instanceof CanvasTextRaster) return wrapper;
    throw new TypeError('Cannot create CanvasTextRaster: the entity already has a different wrapper');
  }

  get antialiasing(): GlyphAntialiasing {
    return this.raw.antialiasing;
  }

  set antialiasing(value: GlyphAntialiasing) {
    this.raw.antialiasing = value;
  }

  get fractionalPositioning(): boolean {
    return this.raw.fractionalPositioning;
  }

  set fractionalPositioning(value: boolean) {
    this.raw.fractionalPositioning = value;
  }

  get hinting(): GlyphHinting {
    return this.raw.hinting;
  }

  set hinting(value: GlyphHinting) {
    this.raw.hinting = value;
  }

  explain(
    hostCanvas: Readonly<HostCanvasCapability>,
    out: CanvasTextRasterExplanation | CanvasTextRasterExplanationRaw,
  ): void {
    explainCanvasTextRaster(out instanceof Entity ? out.raw : out, hostCanvas, this.raw);
  }

  set(hostCanvas: Readonly<HostCanvasCapability>, surface: Readonly<Surface>): boolean {
    return setCanvasTextRaster(hostCanvas, surface, this.raw);
  }
}
