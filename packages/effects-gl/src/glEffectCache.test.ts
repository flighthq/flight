import { createBlurEffect, registerEffectPaddingResolver } from '@flighthq/effects/contract';
import { createWebGlContext } from '@flighthq/host-web/contract';
import { createGlRenderState, createGlRenderTexturePool } from '@flighthq/render-gl/contract';
import { getRenderProxyCache, useRenderCache } from '@flighthq/render/contract';
import { createGlCacheState, getGlRenderCacheTarget } from '@flighthq/scene2d-gl/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import { bakeGlEffectCache, invalidateGlEffectCache } from './glEffectCache.ts';
import { registerGlEffect } from './glEffectRegistry.ts';

describe('bakeGlEffectCache', () => {
  it('runs the explicit passes on padded targets without attaching a cache', () => {
    const state = createGlRenderState(createWebGlContext(document.createElement('canvas')));
    const other = createGlCacheState(state);
    const source = createDisplayObject();
    const pool = createGlRenderTexturePool();
    const effect = createBlurEffect();
    registerEffectPaddingResolver(state, effect.kind, () => ({ left: 3, right: 1, top: 0, bottom: 0 }));
    const runner = vi.fn();
    registerGlEffect(state, effect.kind, runner);
    const cache = bakeGlEffectCache(state, other, pool, source, [effect, effect, effect], { padding: 7 });
    const target = getGlRenderCacheTarget(state, cache);
    expect(target?.width).toBeGreaterThanOrEqual(18);
    expect(runner).toHaveBeenCalledTimes(3);
    expect(runner.mock.calls[0][0].source).toBe(target);
    expect(runner.mock.calls[2][0].dest).toBe(runner.mock.calls[0][0].dest);
    expect(getRenderProxyCache(state, source)).toBeNull();

    invalidateGlEffectCache(state, source, cache);
  });
});

describe('invalidateGlEffectCache', () => {
  it('releases an old bake without removing its replacement', () => {
    const state = createGlRenderState(createWebGlContext(document.createElement('canvas')));
    const other = createGlCacheState(state);
    const source = createDisplayObject();
    const pool = createGlRenderTexturePool();

    const old = bakeGlEffectCache(state, other, pool, source, []);
    useRenderCache(state, source, old);
    const next = bakeGlEffectCache(state, other, pool, source, []);
    useRenderCache(state, source, next);

    invalidateGlEffectCache(state, source, old);
    expect(getGlRenderCacheTarget(state, old)).toBeNull();
    expect(getRenderProxyCache(state, source)).toBe(next);
    invalidateGlEffectCache(state, source, next);
    expect(getRenderProxyCache(state, source)).toBeNull();
  });
});
