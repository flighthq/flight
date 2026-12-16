import type { WgpuColorLutTextureCache, WgpuEffectState as WgpuEffectStateRaw } from '@flighthq/effects-wgpu/contract';
import {
  createWgpuEffectState,
  destroyWgpuEffectState,
  setWgpuEffectVelocityTexture,
} from '@flighthq/effects-wgpu/contract';
import type { EffectStateOptions } from '@flighthq/effects/contract';
import type {
  WgpuRenderState as WgpuRenderStateRaw,
  WgpuRenderTargetPool,
  WgpuTexture,
  WgpuTextureRenderTarget as WgpuTextureRenderTargetRaw,
} from '@flighthq/render-wgpu/contract';

import { ColorLutCache } from './colorLutCache.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { WgpuRenderState } from './wgpuRenderState.ts';
import { WgpuTextureRenderTarget } from './wgpuTextureRenderTarget.ts';

export class WgpuEffectState extends Entity {
  declare readonly raw: WgpuEffectStateRaw;

  constructor(raw: WgpuEffectStateRaw) {
    super(raw);
  }

  static create(state: WgpuRenderState | WgpuRenderStateRaw, options?: Readonly<EffectStateOptions>): WgpuEffectState {
    return new WgpuEffectState(createWgpuEffectState(state instanceof Entity ? state.raw : state, options));
  }

  static override from(raw: WgpuEffectStateRaw): WgpuEffectState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new WgpuEffectState(raw);
    if (wrapper instanceof WgpuEffectState) return wrapper;
    throw new TypeError('Cannot create WgpuEffectState: the entity already has a different wrapper');
  }

  get lutCache(): ColorLutCache {
    const raw = this.raw.lutCache;
    return ColorLutCache.from(raw);
  }

  get lutTexture(): WgpuColorLutTextureCache {
    return this.raw.lutTexture;
  }

  get options(): Readonly<EffectStateOptions> {
    return this.raw.options;
  }

  get pool(): WgpuRenderTargetPool {
    return this.raw.pool;
  }

  get sceneTarget(): WgpuTextureRenderTarget | null {
    const raw = this.raw.sceneTarget;
    return raw === null || raw === undefined ? raw : WgpuTextureRenderTarget.from(raw);
  }

  set sceneTarget(value: WgpuTextureRenderTarget | WgpuTextureRenderTargetRaw | null) {
    this.raw.sceneTarget = value instanceof Entity ? value.raw : value;
  }

  get velocityTexture(): WgpuTexture | null {
    return this.raw.velocityTexture;
  }

  set velocityTexture(texture: WgpuTexture | null) {
    setWgpuEffectVelocityTexture(this.raw, texture);
  }

  destroy(state: WgpuRenderState | WgpuRenderStateRaw): void {
    destroyWgpuEffectState(state instanceof Entity ? state.raw : state, this.raw);
  }
}
