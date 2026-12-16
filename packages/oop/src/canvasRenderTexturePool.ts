import type { RenderTexture } from '@flighthq/render/contract';
import type {
  CanvasRenderState as CanvasRenderStateRaw,
  CanvasRenderTargetPool,
  CanvasRenderTexturePool as CanvasRenderTexturePoolRaw,
} from '@flighthq/scene2d-canvas/contract';
import { createCanvasRenderTexturePool, destroyCanvasRenderTexturePool } from '@flighthq/scene2d-canvas/contract';
import type { HostCanvasCapability } from '@flighthq/surface/contract';

import { CanvasRenderState } from './canvasRenderState.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasRenderTexturePool extends Entity {
  declare readonly raw: CanvasRenderTexturePoolRaw;

  constructor(raw: CanvasRenderTexturePoolRaw) {
    super(raw);
  }

  static create(canvasHost: Readonly<HostCanvasCapability>): CanvasRenderTexturePool {
    return new CanvasRenderTexturePool(createCanvasRenderTexturePool(canvasHost));
  }

  static override from(raw: CanvasRenderTexturePoolRaw): CanvasRenderTexturePool {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasRenderTexturePool(raw);
    if (wrapper instanceof CanvasRenderTexturePool) return wrapper;
    throw new TypeError('Cannot create CanvasRenderTexturePool: the entity already has a different wrapper');
  }

  get destroyed(): boolean {
    return this.raw.destroyed;
  }

  set destroyed(value: boolean) {
    this.raw.destroyed = value;
  }

  get effectTargets(): CanvasRenderTargetPool {
    return this.raw.effectTargets;
  }

  get free(): RenderTexture[] {
    return this.raw.free;
  }

  get leased(): Set<RenderTexture> {
    return this.raw.leased;
  }

  get owner(): CanvasRenderState | null {
    const raw = this.raw.owner;
    return raw === null || raw === undefined ? raw : CanvasRenderState.from(raw);
  }

  set owner(value: CanvasRenderState | CanvasRenderStateRaw | null) {
    this.raw.owner = value instanceof Entity ? value.raw : value;
  }

  destroy(state: CanvasRenderState | CanvasRenderStateRaw): void {
    destroyCanvasRenderTexturePool(state instanceof Entity ? state.raw : state, this.raw);
  }
}
