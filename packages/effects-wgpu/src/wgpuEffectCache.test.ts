import { createBlurEffect, registerEffectPaddingResolver } from '@flighthq/effects/contract';
import {
  createWgpuRenderStateForTest,
  createWgpuRenderTexturePool,
  installWgpuMock,
  getWgpuRenderStateRuntime,
  beginWgpuFrame,
  submitWgpuFrame,
} from '@flighthq/render-wgpu/contract';
import { getRenderProxyCache, useRenderCache } from '@flighthq/render/contract';
import { createWgpuCacheState, getWgpuRenderCacheTarget } from '@flighthq/scene2d-wgpu/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import { bakeWgpuEffectCache, invalidateWgpuEffectCache } from './wgpuEffectCache.ts';
import { registerWgpuEffect } from './wgpuEffectRegistry.ts';

beforeAll(() => installWgpuMock());
afterEach(() => vi.restoreAllMocks());

describe('bakeWgpuEffectCache', () => {
  it.each([true, false])(
    'keeps failed bake attachments alive through submission (standalone %s)',
    async (standalone) => {
      const state = await createWgpuRenderStateForTest();
      const other = createWgpuCacheState(state, state.deviceState);
      const source = createDisplayObject();
      const pool = createWgpuRenderTexturePool();
      const effect = createBlurEffect();
      const events: string[] = [];
      const queue = state.device.queue;
      const submit = queue.submit.bind(queue);
      vi.spyOn(queue, 'submit').mockImplementation((commands) => {
        events.push('submit');
        submit(commands);
      });
      registerWgpuEffect(state, effect.kind, (ctx) => {
        vi.spyOn(ctx.source.texture, 'destroy').mockImplementation(() => {
          events.push('color');
        });
        vi.spyOn(ctx.source.depthStencilTexture, 'destroy').mockImplementation(() => {
          events.push('depth');
        });
        throw new Error('failed bake');
      });
      if (!standalone) beginWgpuFrame(state);
      expect(() => bakeWgpuEffectCache(state, other, pool, source, [effect])).toThrow('failed bake');
      if (!standalone) {
        expect(events).toEqual([]);
        submitWgpuFrame(state);
      }
      expect(events).toEqual(['submit', 'color', 'depth']);
      expect(getRenderProxyCache(state, source)).toBeNull();
    },
  );

  it('runs the explicit passes on padded targets without attaching a cache', async () => {
    const state = await createWgpuRenderStateForTest();
    const other = createWgpuCacheState(state, state.deviceState);
    const source = createDisplayObject();
    const pool = createWgpuRenderTexturePool();
    const effect = createBlurEffect();
    registerEffectPaddingResolver(state, effect.kind, () => ({ left: 3, right: 1, top: 0, bottom: 0 }));
    const runner = vi.fn();
    registerWgpuEffect(state, effect.kind, runner);
    const cache = bakeWgpuEffectCache(state, other, pool, source, [effect, effect, effect], { padding: 7 });
    const target = getWgpuRenderCacheTarget(state, cache);
    expect(target?.width).toBeGreaterThanOrEqual(18);
    expect(runner).toHaveBeenCalledTimes(3);
    expect(runner.mock.calls[0][0].source).toBe(target);
    expect(runner.mock.calls[2][0].dest).toBe(runner.mock.calls[0][0].dest);
    expect(getRenderProxyCache(state, source)).toBeNull();
    expect(getWgpuRenderStateRuntime(state).commandEncoder).toBeNull();
    invalidateWgpuEffectCache(state, source, cache);
  });
});

describe('invalidateWgpuEffectCache', () => {
  it('releases an old bake without removing its replacement', async () => {
    const state = await createWgpuRenderStateForTest();
    const other = createWgpuCacheState(state, state.deviceState);
    const source = createDisplayObject();
    const pool = createWgpuRenderTexturePool();
    beginWgpuFrame(state);
    const encoder = getWgpuRenderStateRuntime(state).commandEncoder;
    const old = bakeWgpuEffectCache(state, other, pool, source, []);
    useRenderCache(state, source, old);
    const next = bakeWgpuEffectCache(state, other, pool, source, []);
    useRenderCache(state, source, next);
    expect(getWgpuRenderStateRuntime(state).commandEncoder).toBe(encoder);
    submitWgpuFrame(state);
    invalidateWgpuEffectCache(state, source, old);
    expect(getWgpuRenderCacheTarget(state, old)).toBeNull();
    expect(getRenderProxyCache(state, source)).toBe(next);
    invalidateWgpuEffectCache(state, source, next);
    expect(getRenderProxyCache(state, source)).toBeNull();
  });
});
