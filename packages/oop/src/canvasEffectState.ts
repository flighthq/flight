import type { CanvasEffectState as CanvasEffectStateRaw } from '@flighthq/effects-canvas/contract';
import { createCanvasEffectState, destroyCanvasEffectState } from '@flighthq/effects-canvas/contract';
import type { EffectStateOptions } from '@flighthq/effects/contract';
import type {
  CanvasRenderState as CanvasRenderStateRaw,
  CanvasRenderTargetPool,
  CanvasTextureRenderTarget as CanvasTextureRenderTargetRaw,
} from '@flighthq/scene2d-canvas/contract';

import type { CanvasRenderState } from './canvasRenderState.ts';
import { CanvasTextureRenderTarget } from './canvasTextureRenderTarget.ts';
import { ColorLutCache } from './colorLutCache.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class CanvasEffectState extends Entity {
  declare readonly raw: CanvasEffectStateRaw;

  constructor(raw: CanvasEffectStateRaw) {
    super(raw);
  }

  static create(
    state: CanvasRenderState | CanvasRenderStateRaw,
    options?: Readonly<EffectStateOptions>,
  ): CanvasEffectState {
    return new CanvasEffectState(createCanvasEffectState(state instanceof Entity ? state.raw : state, options));
  }

  static override from(raw: CanvasEffectStateRaw): CanvasEffectState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CanvasEffectState(raw);
    if (wrapper instanceof CanvasEffectState) return wrapper;
    throw new TypeError('Cannot create CanvasEffectState: the entity already has a different wrapper');
  }

  get lutCache(): ColorLutCache {
    const raw = this.raw.lutCache;
    return ColorLutCache.from(raw);
  }

  get options(): Readonly<EffectStateOptions> {
    return this.raw.options;
  }

  get pool(): CanvasRenderTargetPool {
    return this.raw.pool;
  }

  get sceneTarget(): CanvasTextureRenderTarget | null {
    const raw = this.raw.sceneTarget;
    return raw === null || raw === undefined ? raw : CanvasTextureRenderTarget.from(raw);
  }

  set sceneTarget(value: CanvasTextureRenderTarget | CanvasTextureRenderTargetRaw | null) {
    this.raw.sceneTarget = value instanceof Entity ? value.raw : value;
  }

  destroy(_state: CanvasRenderState | CanvasRenderStateRaw): void {
    destroyCanvasEffectState(_state instanceof Entity ? _state.raw : _state, this.raw);
  }
}
