import { createClipRegionFromContours } from '@flighthq/clip/contract';
import { createMatrix, setRectangle } from '@flighthq/geometry/contract';
import { createViewport, getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import {
  beginGlRenderPass,
  createGlTextureRenderTarget,
  endGlRenderPass,
  getGlRenderStateRuntime,
} from '@flighthq/render-gl/contract';
import { createRenderCache, getRenderProxy2D } from '@flighthq/render/contract';
import { createDisplayObject, setNode2DClip } from '@flighthq/scene2d/contract';

import { createGlCacheState, ensureGlRenderCacheTarget, refreshGlRenderCache } from './glCache.ts';
import { enableGlClipSupport } from './glClip.ts';
import { popGlClipContours, pushGlClipContours } from './glClipContours.ts';
import { createGlState } from './glTestHelper.ts';

const SQUARE = [[0, 0, 50, 0, 50, 50, 0, 50]];

describe('popGlClipContours', () => {
  it('decrements the stencil depth and disables the stencil test at depth 0', () => {
    const { state, gl } = createGlState();
    const runtime = getGlRenderStateRuntime(state);
    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());
    expect(runtime.currentMaskDepth).toBe(1);

    popGlClipContours(state);

    expect(runtime.currentMaskDepth).toBe(0);
    expect(gl.disable).toHaveBeenCalledWith(gl.STENCIL_TEST);
  });
});

describe('pushGlClipContours', () => {
  it('uses GLSL ES 3 and binds a dedicated vertex array', () => {
    const { state, gl } = createGlState();
    const previousVertexArray = gl.createVertexArray()!;
    const previousArrayBuffer = gl.createBuffer()!;
    vi.spyOn(gl, 'getParameter')
      .mockReturnValueOnce(previousVertexArray)
      .mockReturnValueOnce(previousArrayBuffer);

    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());

    const sources = vi.mocked(gl.shaderSource).mock.calls;
    expect(sources[0][1]).toMatch(/^#version 300 es\nin vec2 a_position;/);
    expect(sources[1][1]).toMatch(/^#version 300 es\n/);
    expect(sources[1][1]).toContain('out vec4 fragColor;');
    const binds = vi.mocked(gl.bindVertexArray).mock.calls;
    expect(binds[0][0]).toBeTruthy();
    expect(binds[0][0]).not.toBe(previousVertexArray);
    expect(binds.at(-1)?.[0]).toBe(previousVertexArray);
    expect(vi.mocked(gl.bindBuffer).mock.calls.at(-1)).toEqual([gl.ARRAY_BUFFER, previousArrayBuffer]);
  });

  it('uploads the cache-local clip transform when baking a placed node', () => {
    const { state, gl } = createGlState();
    const cacheState = createGlCacheState(state, state.registries);
    enableGlClipSupport(cacheState);
    const cache = createRenderCache();
    const source = createDisplayObject();
    source.x = 150;
    source.y = 80;
    source.scaleX = 2;
    source.scaleY = 2;
    setRectangle(getNodeLocalBoundsRectangle(source), -10, -6, 50, 50);
    setNode2DClip(source, createClipRegionFromContours(SQUARE, 'nonZero'));

    expect(refreshGlRenderCache(state, cacheState, cache, source, { padding: 7 })).toBe(true);

    expect(gl.uniformMatrix3fv).toHaveBeenCalledWith(expect.anything(), false, [1, 0, 0, 0, 1, 0, 17, 13, 1]);
    expect(cache.transform).toMatchObject({ tx: -17, ty: -13 });
    expect(getRenderProxy2D(cacheState, source)?.transform2D).toMatchObject({ a: 2, d: 2, tx: 150, ty: 80 });
  });

  it('rejects a shared-context cache refresh into the contour target before it can clear coverage', () => {
    const { state, gl } = createGlState();
    const cache = createRenderCache();
    const cacheState = createGlCacheState(state, state.registries);
    const source = createDisplayObject();
    const target = ensureGlRenderCacheTarget(state, cache, 1, 1);
    const pass = beginGlRenderPass(state, target);
    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());
    gl.depthMask(false);
    const stencilClearCount = vi.mocked(gl.clear).mock.calls.length;

    expect(() => refreshGlRenderCache(state, cacheState, cache, source)).toThrow(
      'cannot nest the active framebuffer while a contour clip is live',
    );

    expect(gl.clear).toHaveBeenCalledTimes(stencilClearCount);
    expect(getGlRenderStateRuntime(state).currentMaskDepth).toBe(1);
    endGlRenderPass(pass);
  });

  it('restores the outer framebuffer after a shared-context cache refresh into another target', () => {
    const { state, gl } = createGlState();
    const cacheState = createGlCacheState(state, state.registries);
    const outer = createGlTextureRenderTarget(state, {
      depth: 'depth-stencil',
      height: 64,
      width: 64,
    });
    const viewport = createViewport({
      devicePixelRatio: 1,
      height: 16,
      width: 24,
      x: 4,
      y: 5,
    });

    const pass = beginGlRenderPass(state, outer, undefined, viewport);
    const outerScissor = getGlRenderStateRuntime(state).currentScissorRect;
    refreshGlRenderCache(state, cacheState, createRenderCache(), createDisplayObject());

    expect(vi.mocked(gl.bindFramebuffer).mock.calls.at(-1)?.[1]).toBe(outer.framebuffer);
    expect(getGlRenderStateRuntime(state).currentFramebuffer).toBe(outer.framebuffer);
    expect(getGlRenderStateRuntime(state).currentScissorRect).toEqual(outerScissor);
    endGlRenderPass(pass);
  });

  it('enables the stencil test and clears the buffer when opening the first clip', () => {
    const { state, gl } = createGlState();

    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());

    expect(gl.enable).toHaveBeenCalledWith(gl.STENCIL_TEST);
    expect(gl.clear).toHaveBeenCalledWith(gl.STENCIL_BUFFER_BIT);
    expect(getGlRenderStateRuntime(state).currentMaskDepth).toBe(1);
  });

  it('syncs state.currentShader to the clip program so content draws re-bind their own program', () => {
    const { state } = createGlState();
    const runtime = getGlRenderStateRuntime(state);
    expect(runtime.context.currentShader).toBeNull();

    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());

    // The clip binds its own position-only program; recording it forces the next content draw to detect
    // the change and re-bind, instead of setting its uniforms against the clip program.
    expect(runtime.context.currentShader).not.toBeNull();
  });

  it('re-enables color writes after stencilling so gated content is drawn', () => {
    const { state, gl } = createGlState();

    pushGlClipContours(state, SQUARE, 'nonZero', createMatrix());

    expect(gl.colorMask).toHaveBeenLastCalledWith(true, true, true, true);
  });

  it('uses the even-odd stencil op for an evenOdd winding', () => {
    const { state, gl } = createGlState();

    pushGlClipContours(state, SQUARE, 'evenOdd', createMatrix());

    expect(gl.stencilOp).toHaveBeenCalledWith(gl.KEEP, gl.KEEP, gl.INVERT);
  });
});
