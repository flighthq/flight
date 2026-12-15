import type { ClipRegion } from '@flighthq/clip/contract';
import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createMatrix, createRectangle, multiplyMatrix } from '@flighthq/geometry/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import { createRenderCache, RenderCacheKind, useRenderCache } from '@flighthq/render/contract';
import type { RenderProxy2D } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { enableGlClipSupport, explainGlVectorClip } from './glClip.ts';
import { createGlState } from './glTestHelper.ts';

function makeRectClip(): ClipRegion {
  return {
    [EntityRuntimeKey]: undefined,
    rect: createRectangle(0, 0, 50, 50),
    contours: null,
    winding: 'nonZero',
    version: 0,
  };
}

function makeContourClip(): ClipRegion {
  return {
    [EntityRuntimeKey]: undefined,
    rect: createRectangle(0, 0, 50, 50),
    contours: [[0, 0, 50, 0, 50, 50, 0, 50]],
    winding: 'nonZero',
    version: 0,
  };
}

function makeProxy(source: Node2D, clipDepth: number): RenderProxy2D {
  return { source, transform2D: createMatrix(), clipDepth } as unknown as RenderProxy2D;
}

describe('enableGlClipSupport', () => {
  it('installs the clip hooks on the render state', () => {
    const { state } = createGlState();

    enableGlClipSupport(state);

    expect(state.displayObjectClipHooks).not.toBeNull();
    expect(typeof state.displayObjectClipHooks?.pushClip).toBe('function');
    expect(typeof state.displayObjectClipHooks?.popClip).toBe('function');
    expect(typeof state.displayObjectClipHooks?.finalize).toBe('function');
  });

  it('pushClip enables the scissor test for a rectangle clip', () => {
    const { state, gl } = createGlState();
    enableGlClipSupport(state);
    const source = createDisplayObject();
    source.clip = makeRectClip();

    state.displayObjectClipHooks?.pushClip(state, makeProxy(source, 1), source);

    expect(gl.enable).toHaveBeenLastCalledWith(gl.SCISSOR_TEST);
    expect(getGlRenderStateRuntime(state).clipForms).toEqual(['rect']);
  });

  it('pushClip enables the stencil test for a contour clip', () => {
    const { state, gl } = createGlState();
    enableGlClipSupport(state);
    const source = createDisplayObject();
    source.clip = makeContourClip();

    state.displayObjectClipHooks?.pushClip(state, makeProxy(source, 1), source);

    expect(gl.enable).toHaveBeenCalledWith(gl.STENCIL_TEST);
    const runtime = getGlRenderStateRuntime(state);
    expect(runtime.clipForms).toEqual(['contour']);
    expect(runtime.currentMaskDepth).toBe(1);
  });

  it('suppresses only the contour subtree when its stencil attachment is absent', () => {
    const { state, gl } = createGlState();
    vi.mocked(gl.getParameter).mockReturnValue(0);
    enableGlClipSupport(state);
    const parent = createDisplayObject();
    const child = createDisplayObject();
    parent.clip = makeRectClip();
    child.clip = makeContourClip();

    state.displayObjectClipHooks?.pushClip(state, makeProxy(parent, 1), parent);
    const parentScissor = getGlRenderStateRuntime(state).currentScissorRect;
    const childProxy = makeProxy(child, 2);
    state.displayObjectClipHooks?.pushClip(state, childProxy, child);

    expect(gl.enable).not.toHaveBeenCalledWith(gl.STENCIL_TEST);
    expect(getGlRenderStateRuntime(state).currentScissorRect).toMatchObject({ height: 0, width: 0 });
    state.displayObjectClipHooks?.popClip(state, childProxy, child);
    expect(getGlRenderStateRuntime(state).currentScissorRect).toEqual(parentScissor);
  });

  it('maps a cached node clip in the node space, not offset by its cache origin', () => {
    const { state, gl } = createGlState();
    enableGlClipSupport(state);
    const source = createDisplayObject();
    source.clip = makeRectClip();
    // World transform under a translated and scaled parent, and a cache baked from a nonzero origin.
    const world = createMatrix(1.5, 0, 0, 1.5, 20, 10);
    const cache = createRenderCache();
    cache.transform.tx = 20;
    cache.transform.ty = 30;
    useRenderCache(state, source, cache);

    const uncached = makeProxy(source, 1);
    uncached.transform2D = world;
    state.displayObjectClipHooks?.pushClip(state, uncached, source);
    const expected = vi.mocked(gl.scissor).mock.lastCall;
    state.displayObjectClipHooks?.finalize(state);

    const cached = makeProxy(source, 1);
    cached.kind = RenderCacheKind;
    multiplyMatrix(cached.transform2D, world, cache.transform);
    state.displayObjectClipHooks?.pushClip(state, cached, source);

    expect(expected).toEqual([20, 15, 75, 75]);
    expect(vi.mocked(gl.scissor).mock.lastCall).toEqual(expected);
  });

  it('pushClip does nothing when the source has no clip', () => {
    const { state } = createGlState();
    enableGlClipSupport(state);
    const source = createDisplayObject();

    state.displayObjectClipHooks?.pushClip(state, makeProxy(source, 0), source);

    expect(getGlRenderStateRuntime(state).clipForms).toEqual([]);
  });

  it('popClip unwinds forms down to the source parent depth', () => {
    const { state } = createGlState();
    enableGlClipSupport(state);
    const source = createDisplayObject();
    source.clip = makeRectClip();
    state.displayObjectClipHooks?.pushClip(state, makeProxy(source, 1), source);

    // A sibling at the same depth carrying its own clip pops the previous one first.
    state.displayObjectClipHooks?.popClip(state, makeProxy(source, 1), source);

    expect(getGlRenderStateRuntime(state).clipForms).toEqual([]);
  });

  it('finalize pops every remaining clip form', () => {
    const { state } = createGlState();
    enableGlClipSupport(state);
    const rectSource = createDisplayObject();
    rectSource.clip = makeRectClip();
    const contourSource = createDisplayObject();
    contourSource.clip = makeContourClip();
    state.displayObjectClipHooks?.pushClip(state, makeProxy(rectSource, 1), rectSource);
    state.displayObjectClipHooks?.pushClip(state, makeProxy(contourSource, 2), contourSource);

    state.displayObjectClipHooks?.finalize(state);

    expect(getGlRenderStateRuntime(state).clipForms).toEqual([]);
  });
});

describe('explainGlVectorClip', () => {
  it('reports why the currently bound framebuffer cannot realize a contour', () => {
    const { state, gl } = createGlState();

    expect(explainGlVectorClip(state)).toBeNull();

    vi.mocked(gl.getParameter).mockReturnValue(0);
    expect(explainGlVectorClip(state)).toBe('GL vector clipping requires a stencil attachment');
  });
});
