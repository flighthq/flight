import { createClipRegionFromRectangle } from '@flighthq/clip/contract';
import { createMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import { createRenderCache, createRenderProxy2D, RenderCacheKind, useRenderCache } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import { enableDomClipSupport } from './domClip.ts';
import { getDomRenderStateRuntime } from './domRenderState.ts';
import { createDomRenderState } from './domRenderState.ts';

describe('enableDomClipSupport', () => {
  it('sets DOM clip hooks on the render state', () => {
    const state = createDomRenderState(document.createElement('div'));

    enableDomClipSupport(state);

    expect(state.displayObjectClipHooks).not.toBeNull();
  });

  it('maps a cached node clip in the node space, not offset by its cache origin', () => {
    const state = createDomRenderState(document.createElement('div'));
    enableDomClipSupport(state);
    const source = createDisplayObject();
    source.clip = createClipRegionFromRectangle({ x: 40, y: 40, width: 50, height: 50 });
    // World transform under a translated and scaled parent, and a cache baked from a nonzero origin.
    const world = createMatrix(2, 0, 0, 2, 100, 100);
    const cache = createRenderCache();
    cache.transform.tx = 30;
    cache.transform.ty = 30;
    useRenderCache(state, source, cache);
    const stack = getDomRenderStateRuntime(state).domClipStack;

    const cached = createRenderProxy2D(state, source);
    cached.kind = RenderCacheKind;
    multiplyMatrix(cached.transform2D, world, cache.transform);
    state.displayObjectClipHooks?.pushClip(state, cached, source);

    // Local 40..90 under scale 2 at 100 is scene 180..280.
    expect(stack[stack.length - 1]).toMatchObject({ left: 180, top: 180, right: 280, bottom: 280 });
  });
});
