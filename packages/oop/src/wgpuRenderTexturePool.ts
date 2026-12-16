import type {
  WgpuDevice as WgpuDeviceRaw,
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuRenderTargetPool,
  WgpuRenderTexturePool as WgpuRenderTexturePoolRaw,
} from '@flighthq/render-wgpu/contract';
import { createWgpuRenderTexturePool, destroyWgpuRenderTexturePool } from '@flighthq/render-wgpu/contract';
import type { RenderTexture } from '@flighthq/render/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { WgpuDevice } from './wgpuDevice.ts';
import type { WgpuRenderState } from './wgpuRenderState.ts';

export class WgpuRenderTexturePool extends Entity {
  declare readonly raw: WgpuRenderTexturePoolRaw;

  constructor(raw: WgpuRenderTexturePoolRaw = createWgpuRenderTexturePool()) {
    super(raw);
  }

  static create(): WgpuRenderTexturePool {
    return new WgpuRenderTexturePool(createWgpuRenderTexturePool());
  }

  static override from(raw: WgpuRenderTexturePoolRaw): WgpuRenderTexturePool {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuRenderTexturePool(raw);
    if (wrapper instanceof WgpuRenderTexturePool) return wrapper;
    throw new TypeError('Cannot create WgpuRenderTexturePool: the entity already has a different wrapper');
  }

  get destroyed(): boolean {
    return this.raw.destroyed;
  }

  set destroyed(value: boolean) {
    this.raw.destroyed = value;
  }

  get device(): WgpuDevice | null {
    const raw = this.raw.device;
    return raw === null || raw === undefined ? raw : WgpuDevice.from(raw);
  }

  set device(value: WgpuDevice | WgpuDeviceRaw | null) {
    this.raw.device = value instanceof Entity ? value.raw : value;
  }

  get effectTargets(): WgpuRenderTargetPool {
    return this.raw.effectTargets;
  }

  set effectTargets(value: WgpuRenderTargetPool) {
    this.raw.effectTargets = value;
  }

  get free(): RenderTexture[] {
    return this.raw.free;
  }

  set free(value: RenderTexture[]) {
    this.raw.free = value;
  }

  get leased(): Set<RenderTexture> {
    return this.raw.leased;
  }

  set leased(value: Set<RenderTexture>) {
    this.raw.leased = value;
  }

  destroy(state: WgpuRenderState | WgpuRenderStateRaw): void {
    destroyWgpuRenderTexturePool(state instanceof Entity ? state.raw : state, this.raw);
  }
}
