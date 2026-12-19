import { computeEffectPadding } from '@flighthq/effects/contract';
import type { Effect } from '@flighthq/effects/contract';
import {
  acquireGlTextureRenderTarget,
  releaseGlTextureRenderTarget,
  clearGlRenderTarget,
  withGlRenderState,
} from '@flighthq/render-gl/contract';
import type { GlRenderState, GlRenderTexturePool, GlTextureRenderTarget } from '@flighthq/render-gl/contract';
import { createRenderCache, getRenderProxyCache, setRenderProxyAdapter } from '@flighthq/render/contract';
import type { RenderCache, RenderCacheRefreshOptions } from '@flighthq/render/contract';
import { refreshGlRenderCache, releaseGlRenderCache, getGlRenderCacheTarget } from '@flighthq/scene2d-gl/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { _createGlChainInputs } from './glChainInputs.ts';
import { applyGlEffectBlitPass } from './glEffectBlitShader.ts';
import { getGlEffectRunner } from './glEffectRegistry.ts';

/** Capture once during a frame, outside a pass. Call useRenderCache separately to replace the source. */
export function bakeGlEffectCache(
  state: GlRenderState,
  cacheState: GlRenderState,
  pool: GlRenderTexturePool,
  source: Node2D,
  effects: ReadonlyArray<Readonly<Effect>>,
  options?: Readonly<RenderCacheRefreshOptions>,
): RenderCache {
  if (state === cacheState) throw new Error('Use a separate cache state');
  const padding = { left: 0, right: 0, top: 0, bottom: 0 };
  computeEffectPadding(padding, state, effects);
  const cache = createRenderCache();
  try {
    refreshGlRenderCache(state, cacheState, cache, source, {
      ...options,
      padding: Math.ceil(Math.max(options?.padding ?? 0, padding.left, padding.right, padding.top, padding.bottom)),
    });
    const original = getGlRenderCacheTarget(state, cache);
    if (!original) throw new Error('Missing render cache target');
    const chain = _createGlChainInputs(state, pool.effectTargets, original);
    const scratch: GlTextureRenderTarget[] = [];
    try {
      withGlRenderState(state, () => {
        let current = original;
        let index = 0;
        for (const effect of effects) {
          const runner = getGlEffectRunner(state, effect.kind);
          if (!runner) continue;
          const { width, height, format, colorSpace } = original;
          const dest = effect.stepName
            ? chain.acquire(original)
            : (scratch[index] ??= acquireGlTextureRenderTarget(state, pool.effectTargets, {
                width,
                height,
                format,
                colorSpace,
              }));
          if (!effect.stepName) clearGlRenderTarget(dest, { color: [0, 0, 0, 0] });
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
          clearGlRenderTarget(original, { color: [0, 0, 0, 0] });
          applyGlEffectBlitPass(state, current, original);
        }
      });
    } finally {
      chain.release();
      for (const item of scratch) releaseGlTextureRenderTarget(pool.effectTargets, item);
    }
    return cache;
  } catch (error) {
    releaseGlRenderCache(state, cache);
    throw error;
  }
}

/** Release after frame submission. Leave a newer replacement adapter attached. */
export function invalidateGlEffectCache(state: GlRenderState, source: Node2D, cache: RenderCache): void {
  if (getRenderProxyCache(state, source) === cache) setRenderProxyAdapter(state, source, null);
  releaseGlRenderCache(state, cache);
}
