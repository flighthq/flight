import type {
  GlCustomTexture as GlCustomTextureRaw,
  GlCustomTextureView as GlCustomTextureViewRaw,
} from '@flighthq/render-gl/contract';
import { createGlCustomTextureView, destroyGlCustomTextureView } from '@flighthq/render-gl/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { GlCustomTexture } from './glCustomTexture.ts';

export class GlCustomTextureView extends Entity {
  declare readonly raw: GlCustomTextureViewRaw;

  constructor(raw: GlCustomTextureViewRaw) {
    super(raw);
  }

  static createGlCustomTextureView(
    texture: GlCustomTexture | GlCustomTextureRaw,
    baseMipLevel: number,
    mipLevelCount: number,
  ): GlCustomTextureView | null {
    const raw = createGlCustomTextureView(
      texture instanceof Entity ? texture.raw : texture,
      baseMipLevel,
      mipLevelCount,
    );
    return raw === null || raw === undefined ? raw : GlCustomTextureView.from(raw);
  }

  static override from(raw: GlCustomTextureViewRaw): GlCustomTextureView {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlCustomTextureView(raw);
    if (wrapper instanceof GlCustomTextureView) return wrapper;
    throw new TypeError('Cannot create GlCustomTextureView: the entity already has a different wrapper');
  }

  get baseMipLevel(): number {
    return this.raw.baseMipLevel;
  }

  get mipLevelCount(): number {
    return this.raw.mipLevelCount;
  }

  get texture(): GlCustomTexture {
    const raw = this.raw.texture;
    return GlCustomTexture.from(raw);
  }

  destroy(): void {
    destroyGlCustomTextureView(this.raw);
  }
}
