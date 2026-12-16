import type { GlColorLutTextureCache, GlEffectState as GlEffectStateRaw } from '@flighthq/effects-gl/contract';
import { createGlEffectState, destroyGlEffectState, setGlEffectVelocityTexture } from '@flighthq/effects-gl/contract';
import type { EffectStateOptions } from '@flighthq/effects/contract';
import type {
  GlRenderState as GlRenderStateRaw,
  GlTextureRenderTarget as GlTextureRenderTargetRaw,
  GlTextureRenderTargetPool,
} from '@flighthq/render-gl/contract';

import { ColorLutCache } from './colorLutCache.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';
import type { GlRenderState } from './glRenderState.ts';
import { GlTextureRenderTarget } from './glTextureRenderTarget.ts';

export class GlEffectState extends Entity {
  declare readonly raw: GlEffectStateRaw;

  constructor(raw: GlEffectStateRaw) {
    super(raw);
  }

  static create(_state: GlRenderState | GlRenderStateRaw, options?: Readonly<EffectStateOptions>): GlEffectState {
    return new GlEffectState(createGlEffectState(_state instanceof Entity ? _state.raw : _state, options));
  }

  static override from(raw: GlEffectStateRaw): GlEffectState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new GlEffectState(raw);
    if (wrapper instanceof GlEffectState) return wrapper;
    throw new TypeError('Cannot create GlEffectState: the entity already has a different wrapper');
  }

  get lutCache(): ColorLutCache {
    const raw = this.raw.lutCache;
    return ColorLutCache.from(raw);
  }

  get lutTexture(): GlColorLutTextureCache {
    return this.raw.lutTexture;
  }

  get options(): Readonly<EffectStateOptions> {
    return this.raw.options;
  }

  get pool(): GlTextureRenderTargetPool {
    return this.raw.pool;
  }

  get sceneTarget(): GlTextureRenderTarget | null {
    const raw = this.raw.sceneTarget;
    return raw === null || raw === undefined ? raw : GlTextureRenderTarget.from(raw);
  }

  set sceneTarget(value: GlTextureRenderTarget | GlTextureRenderTargetRaw | null) {
    this.raw.sceneTarget = value instanceof Entity ? value.raw : value;
  }

  get velocityTexture(): WebGLTexture | null {
    return this.raw.velocityTexture;
  }

  set velocityTexture(texture: WebGLTexture | null) {
    setGlEffectVelocityTexture(this.raw, texture);
  }

  destroy(state: GlRenderState | GlRenderStateRaw): void {
    destroyGlEffectState(state instanceof Entity ? state.raw : state, this.raw);
  }
}
