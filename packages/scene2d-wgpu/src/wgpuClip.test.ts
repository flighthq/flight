import { createClipRegionFromRectangle } from '@flighthq/clip/contract';
import { createMatrix, createRectangle, multiplyMatrix } from '@flighthq/geometry/contract';
import {
  beginWgpuScreenRenderPassForTest,
  createWgpuRenderStateForTest,
  getWgpuRenderStateRuntime,
  installWgpuMock,
  submitWgpuFrame,
} from '@flighthq/render-wgpu/contract';
import { createRenderCache, RenderCacheKind, useRenderCache } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import { enableWgpuClipSupport } from './wgpuClip.ts';

beforeAll(() => {
  installWgpuMock();
});

describe('enableWgpuClipSupport', () => {
  it('sets displayObjectClipHooks', async () => {
    const state = await createWgpuRenderStateForTest();
    enableWgpuClipSupport(state);
    expect(state.displayObjectClipHooks).not.toBeNull();
  });

  it('maps a cached node clip in the node space, not offset by its cache origin', async () => {
    const state = await createWgpuRenderStateForTest();
    beginWgpuScreenRenderPassForTest(state);
    enableWgpuClipSupport(state);
    const runtime = getWgpuRenderStateRuntime(state);
    const source = createDisplayObject();
    source.clip = createClipRegionFromRectangle(createRectangle(0, 0, 50, 50));
    // World transform under a translated and scaled parent, and a cache baked from a nonzero origin.
    const world = createMatrix(1.5, 0, 0, 1.5, 20, 10);
    const cache = createRenderCache();
    cache.transform.tx = 20;
    cache.transform.ty = 30;
    useRenderCache(state, source, cache);
    const cached = {
      source,
      transform2D: createMatrix(),
      clipDepth: 1,
      kind: RenderCacheKind,
    } as unknown as RenderProxy2D;
    multiplyMatrix(cached.transform2D, world, cache.transform);

    state.displayObjectClipHooks?.pushClip(state, cached, source);

    expect(runtime.currentScissorRect).toEqual({ x: 20, y: 10, width: 75, height: 75 });
    submitWgpuFrame(state);
  });
});
