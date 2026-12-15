import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createMatrix, createRectangle, multiplyMatrix } from '@flighthq/geometry/contract';
import { createRenderCache, createRenderProxy2D, RenderCacheKind, useRenderCache } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import { enableCanvasClip } from './canvasClip.ts';
import { createCanvasRenderState } from './canvasTestSupport.ts';

describe('enableCanvasClip', () => {
  it('sets the display object clip hooks on the render state', () => {
    const state = createCanvasRenderState(document.createElement('canvas'));

    enableCanvasClip(state);

    expect(state.displayObjectClipHooks).not.toBeNull();
  });

  it('maps a cached node clip in the node space, not offset by its cache origin', () => {
    const state = createCanvasRenderState(document.createElement('canvas'));
    enableCanvasClip(state);
    const source = createDisplayObject();
    source.clip = {
      [EntityRuntimeKey]: undefined,
      rect: createRectangle(40, 40, 50, 50),
      contours: null,
      winding: 'nonZero',
      version: 0,
    };
    // World transform under a translated and scaled parent, and a cache baked from a nonzero origin.
    const world = createMatrix(2, 0, 0, 2, 100, 100);
    const cache = createRenderCache();
    cache.transform.tx = 30;
    cache.transform.ty = 30;
    useRenderCache(state, source, cache);
    const setTransform = vi.spyOn(state.context, 'setTransform');

    const uncached = createRenderProxy2D(state, source);
    uncached.transform2D = world;
    state.displayObjectClipHooks?.pushClip(state, uncached, source);
    const expected = setTransform.mock.lastCall;
    state.displayObjectClipHooks?.finalize(state);
    setTransform.mockClear();

    const cached = createRenderProxy2D(state, source);
    cached.kind = RenderCacheKind;
    multiplyMatrix(cached.transform2D, world, cache.transform);
    state.displayObjectClipHooks?.pushClip(state, cached, source);

    expect(expected?.slice(0, 6)).toEqual([2, 0, 0, 2, 100, 100]);
    expect(setTransform.mock.lastCall).toEqual(expected);
  });
});
