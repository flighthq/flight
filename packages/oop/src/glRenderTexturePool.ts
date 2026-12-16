import type {
  GlContext,
  GlRenderState as GlRenderStateRaw,
  GlRenderTexturePool as GlRenderTexturePoolRaw,
  GlTextureRenderTargetPool,
} from '@flighthq/render-gl/contract';
import { createGlRenderTexturePool, destroyGlRenderTexturePool } from '@flighthq/render-gl/contract';
import type { RenderTexture } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';

export class GlRenderTexturePool extends Entity {
  declare readonly raw: GlRenderTexturePoolRaw;

  constructor(raw: GlRenderTexturePoolRaw = createGlRenderTexturePool()) {
    super(raw);
  }

  static create(): GlRenderTexturePool {
    return new GlRenderTexturePool(createGlRenderTexturePool());
  }

  static override from(raw: GlRenderTexturePoolRaw): GlRenderTexturePool {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlRenderTexturePool(raw);
    if (wrapper instanceof GlRenderTexturePool) return wrapper;
    throw new TypeError('Cannot create GlRenderTexturePool: the entity already has a different wrapper');
  }

  get context(): GlContext | null {
    return this.raw.context;
  }

  set context(value: GlContext | null) {
    this.raw.context = value;
  }

  get destroyed(): boolean {
    return this.raw.destroyed;
  }

  set destroyed(value: boolean) {
    this.raw.destroyed = value;
  }

  get effectTargets(): GlTextureRenderTargetPool {
    return this.raw.effectTargets;
  }

  get free(): RenderTexture[] {
    return this.raw.free;
  }

  get leased(): Set<RenderTexture> {
    return this.raw.leased;
  }

  destroy(state: GlRenderState | GlRenderStateRaw): void {
    destroyGlRenderTexturePool(state instanceof Entity ? state.raw : state, this.raw);
  }
}
