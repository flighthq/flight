import { computeEffectPadding } from '@flighthq/effects/contract';
import type { Effect } from '@flighthq/effects/contract';
import {
  beginWgpuFrame,
  submitWgpuFrame,
  getWgpuRenderStateRuntime,
  acquireWgpuTextureRenderTarget,
  releaseWgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState, WgpuRenderTexturePool, WgpuTextureRenderTarget } from '@flighthq/render-wgpu/contract';
import { createRenderCache, getRenderProxyCache, setRenderProxyAdapter } from '@flighthq/render/contract';
import type { RenderCache, RenderCacheRefreshOptions } from '@flighthq/render/contract';
import {
  refreshWgpuRenderCache,
  releaseWgpuRenderCache,
  getWgpuRenderCacheTarget,
} from '@flighthq/scene2d-wgpu/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { _createWgpuChainInputs } from './wgpuChainInputs.ts';
import { applyWgpuEffectBlitPass } from './wgpuEffectBlitShader.ts';
import { clearWgpuEffectTarget } from './wgpuEffectPass.ts';
import { getWgpuEffectRunner } from './wgpuEffectRegistry.ts';

/** Capture once outside a pass, opening a frame if needed. Call useRenderCache separately to replace the source. */
export function bakeWgpuEffectCache(
  state: WgpuRenderState,
  cacheState: WgpuRenderState,
  pool: WgpuRenderTexturePool,
  source: Node2D,
  effects: ReadonlyArray<Readonly<Effect>>,
  options?: Readonly<RenderCacheRefreshOptions>,
): RenderCache {
  if (state === cacheState) throw new Error('Use a separate cache state');
  const padding = { left: 0, right: 0, top: 0, bottom: 0 };
  computeEffectPadding(padding, state, effects);
  const cache = createRenderCache();
  const standalone = !getWgpuRenderStateRuntime(state).commandEncoder;
  if (standalone) beginWgpuFrame(state);
  try {
    refreshWgpuRenderCache(state, cacheState, cache, source, {
      ...options,
      padding: Math.ceil(Math.max(options?.padding ?? 0, padding.left, padding.right, padding.top, padding.bottom)),
    });
    const original = getWgpuRenderCacheTarget(state, cache);
    if (!original) throw new Error('Missing render cache target');
    const chain = _createWgpuChainInputs(state, pool.effectTargets, original);
    const scratch: WgpuTextureRenderTarget[] = [];
    try {
      let current = original;
      let index = 0;
      for (const effect of effects) {
        const runner = getWgpuEffectRunner(state, effect.kind);
        if (!runner) continue;
        const { width, height, format, colorSpace } = original;
        const dest = effect.stepName
          ? chain.acquire(original)
          : (scratch[index] ??= acquireWgpuTextureRenderTarget(state, pool.effectTargets, {
              width,
              height,
              format,
              colorSpace,
            }));
        if (!effect.stepName) clearWgpuEffectTarget(state, dest);
        runner(
          {
            state,
            source: current,
            dest,
            pool: pool.effectTargets,
            chainInputs: chain.inputs,
            sceneDepthTexture: null,
            sceneVelocityTexture: null,
          },
          effect,
        );
        chain.save(effect.stepName, dest);
        current = dest;
        index ^= 1;
      }
      if (current !== original) {
        clearWgpuEffectTarget(state, original);
        applyWgpuEffectBlitPass(state, current, original);
      }
    } finally {
      chain.release();
      for (const item of scratch) releaseWgpuTextureRenderTarget(pool.effectTargets, item);
    }
    return cache;
  } catch (error) {
    releaseWgpuRenderCache(state, cache);
    throw error;
  } finally {
    if (standalone) submitWgpuFrame(state);
  }
}

/** Release after frame submission. Leave a newer replacement adapter attached. */
export function invalidateWgpuEffectCache(state: WgpuRenderState, source: Node2D, cache: RenderCache): void {
  if (getRenderProxyCache(state, source) === cache) setRenderProxyAdapter(state, source, null);
  releaseWgpuRenderCache(state, cache);
}
