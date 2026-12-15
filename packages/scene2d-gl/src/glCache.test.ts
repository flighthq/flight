import { allocateEntity } from '@flighthq/entity/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import * as renderGl from '@flighthq/render-gl/contract';
import type { GlRenderState, GlTextureRenderTarget } from '@flighthq/render-gl/contract';
import { createRenderCache, getRenderProxy2D, RenderCacheKind, useRenderCache } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';

import {
  createGlCacheState,
  glRenderCacheRenderer,
  enableGlRenderCache,
  ensureGlRenderCacheTarget,
  getGlRenderCacheTarget,
  refreshGlRenderCache,
  releaseGlRenderCache,
} from './glCache.ts';
import { registerGlColorAdjustmentMaterialFeature } from './glColorAdjustmentMaterialFeature.ts';
import * as glNode2D from './glNode2D.ts';
import * as glQuadBatchWriter from './glQuadBatchWriter.ts';

// The GL render-target lifecycle (@flighthq/render-gl) and the two local collaborators
// ./glQuadBatchWriter and ./glNode2D are stubbed so cache orchestration can be unit-tested without a real
// GL pipeline: createGlTextureRenderTarget returns a plain descriptor, and the composite, batch-flush and
// subtree-render calls become spies for the call and ordering assertions below.
beforeEach(() => {
  vi.spyOn(glQuadBatchWriter, 'flushGlQuadBatchWriter').mockImplementation((() => {}) as never);
  vi.spyOn(renderGl, 'beginGlRenderPass').mockImplementation((() => {}) as never);
  vi.spyOn(renderGl, 'getGlCurrentRenderPass').mockImplementation(((state: GlRenderState) => ({
    gl: state.gl,
    state,
    target: null,
  })) as never);
  vi.spyOn(renderGl, 'createGlTextureRenderTarget').mockImplementation(((
    _state: unknown,
    descriptor: { width: number; height: number; depth?: 'none' | 'depth-stencil' },
  ): GlTextureRenderTarget => {
    const depth = descriptor.depth ?? 'none';
    const texture = {} as WebGLTexture;
    const out = allocateEntity<any>() as any;
    out.requestedAxes = {
      width: descriptor.width,
      height: descriptor.height,
      format: 'rgba8',
      colorAttachments: 1,
      colorFormats: ['rgba8'],
      sampleCount: 1,
      depth,
      colorSpace: 'srgb',
    };
    out.framebuffer = {} as WebGLFramebuffer;
    out.resolveFramebuffer = null;
    out.texture = texture;
    out.textures = [texture];
    out.depthTexture = null;
    out.colorRenderbuffers = [];
    out.depthStencilRenderbuffer = null;
    out.format = 'rgba8';
    out.colorAttachments = 1;
    out.colorFormats = ['rgba8'];
    out.depth = depth;
    out.colorSpace = 'srgb';
    out.sampleCount = 1;
    out.width = descriptor.width;
    out.height = descriptor.height;
    return out;
  }) as never);
  vi.spyOn(renderGl, 'destroyGlTextureRenderTarget').mockImplementation((() => {}) as never);
  vi.spyOn(renderGl, 'drawGlTextureRenderTargetResult').mockImplementation((() => {}) as never);
  vi.spyOn(renderGl, 'endGlRenderPass').mockImplementation((() => {}) as never);
  vi.spyOn(renderGl, 'resizeGlTextureRenderTarget').mockImplementation(((
    _state: unknown,
    target: GlTextureRenderTarget,
    width: number,
    height: number,
  ) => {
    target.width = width;
    target.height = height;
  }) as never);
  vi.spyOn(glNode2D, 'renderGlScene2D').mockImplementation((() => {}) as never);
});

afterEach(() => vi.restoreAllMocks());

function fakeScreen(options = {}): GlRenderState {
  const gl = document.createElement('canvas').getContext('webgl2')!;
  return renderGl.createGlRenderState(gl, options);
}

function makeCacheNode(source: unknown): any {
  return {
    source,
    kind: RenderCacheKind,
    transform2D: createMatrix(),
    alpha: 1,
    blendMode: null,
    colorMatrix: null,
    colorScaleBias: null,
  };
}

describe('createGlCacheState', () => {
  it('copies renderers and shares the GL context but keeps its own node map', () => {
    const screen = fakeScreen();
    enableGlRenderCache(screen);
    const cacheState = createGlCacheState(screen, { ...renderGl.getGlRenderStateRuntime(screen).registries });
    expect(renderGl.getGlRenderStateRuntime(cacheState).registries.nodeRenderers.get(RenderCacheKind)).toEqual(
      glRenderCacheRenderer,
    );
    expect((cacheState as any).gl).toBe((screen as any).gl);
    expect(renderGl.getGlRenderStateRuntime(cacheState).renderProxyMap).not.toBe(
      renderGl.getGlRenderStateRuntime(screen).renderProxyMap,
    );
  });

  it('does not retain the context tier when an owned cache state is left undisposed', () => {
    const screen = fakeScreen();
    const teardown = vi.fn();
    renderGl.getGlRenderStateRuntime(screen).context.teardowns.push(teardown);

    createGlCacheState(screen, screen.registries);
    renderGl.destroyGlRenderState(screen);

    expect(teardown).toHaveBeenCalledOnce();
  });
});

describe('enableGlRenderCache', () => {
  it('registers the renderer for the render cache kind', () => {
    const state = fakeScreen();
    enableGlRenderCache(state);
    expect(renderGl.getGlRenderStateRuntime(state).registries.nodeRenderers.get(RenderCacheKind)).toEqual(
      glRenderCacheRenderer,
    );
  });
});

describe('ensureGlRenderCacheTarget', () => {
  it('creates a stencil-backed target sized to the request', () => {
    const state = fakeScreen();
    const target = ensureGlRenderCacheTarget(state, createRenderCache(), 64, 32);
    expect(target.width).toBe(64);
    expect(target.height).toBe(32);
    expect(target.depth).toBe('depth-stencil');
  });

  it('reuses and resizes the same target on subsequent calls', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const first = ensureGlRenderCacheTarget(state, cache, 64, 32);
    const second = ensureGlRenderCacheTarget(state, cache, 16, 16);
    expect(second).toBe(first);
    expect(second.width).toBe(16);
  });

  it('keeps targets isolated per state for the same handle', () => {
    const stateA = fakeScreen();
    const stateB = fakeScreen();
    const cache = createRenderCache();
    expect(ensureGlRenderCacheTarget(stateA, cache, 8, 8)).not.toBe(ensureGlRenderCacheTarget(stateB, cache, 8, 8));
  });
});

describe('getGlRenderCacheTarget', () => {
  it('returns null before a target is allocated', () => {
    expect(getGlRenderCacheTarget(fakeScreen(), createRenderCache())).toBeNull();
  });

  it('returns the allocated target', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const target = ensureGlRenderCacheTarget(state, cache, 8, 8);
    expect(getGlRenderCacheTarget(state, cache)).toBe(target);
  });
});

describe('glRenderCacheRenderer', () => {
  it('does nothing when no cache is attached to the source', () => {
    const state = fakeScreen();
    glRenderCacheRenderer.submit(state, makeCacheNode(createDisplayObject()));
    expect(renderGl.drawGlTextureRenderTargetResult).not.toHaveBeenCalled();
  });

  it('composites the cache target attached to the source node', () => {
    const state = fakeScreen();
    const obj = createDisplayObject();
    const cache = createRenderCache();
    useRenderCache(state, obj, cache);
    const target = ensureGlRenderCacheTarget(state, cache, 16, 16);
    glRenderCacheRenderer.submit(state, makeCacheNode(obj));
    expect(renderGl.drawGlTextureRenderTargetResult).toHaveBeenCalledWith(
      expect.objectContaining({ state }),
      expect.anything(),
      target,
      expect.anything(),
    );
  });

  it('applies the node colour scale and bias to the composite through the colour fold', () => {
    const state = fakeScreen();
    registerGlColorAdjustmentMaterialFeature(state);
    const drawTriangles = vi.spyOn(renderGl, 'drawGlTriangles').mockImplementation((() => {}) as never);
    const obj = createDisplayObject();
    const cache = createRenderCache();
    useRenderCache(state, obj, cache);
    const target = ensureGlRenderCacheTarget(state, cache, 16, 8);
    const node = makeCacheNode(obj);
    node.alpha = 0.5;
    node.colorScaleBias = {
      alphaBias: 0,
      alphaScale: 1,
      blueBias: 0,
      blueScale: 1,
      greenBias: 0,
      greenScale: 1,
      redBias: 0.2,
      redScale: 0.5,
    };

    glRenderCacheRenderer.submit(state, node);

    expect(renderGl.drawGlTextureRenderTargetResult).not.toHaveBeenCalled();
    const [, quad, texture, , alpha, colorMatrix] = drawTriangles.mock.calls[0];
    expect(Array.from(quad.positions)).toEqual([0, 0, 16, 0, 0, 8, 16, 8]);
    // V flipped like the plain composite: render-target textures store GL's bottom-left origin.
    expect(Array.from(quad.uvs)).toEqual([0, 1, 0, 1, 1, 0, 0, 0, 0, 1, 0, 0]);
    expect(texture).toEqual({ straightAlpha: false, texture: target.texture });
    expect(alpha).toBe(0.5);
    expect(colorMatrix![0]).toBe(0.5);
    expect(colorMatrix![4]).toBeCloseTo(0.2, 6);
    expect([colorMatrix![6], colorMatrix![12], colorMatrix![18]]).toEqual([1, 1, 1]);
  });

  it('flushes pending batched geometry before the immediate composite', () => {
    const state = fakeScreen();
    const obj = createDisplayObject();
    const cache = createRenderCache();
    useRenderCache(state, obj, cache);
    ensureGlRenderCacheTarget(state, cache, 16, 16);
    glRenderCacheRenderer.submit(state, makeCacheNode(obj));
    // The composite draws an immediate quad outside the quad-batch writer; geometry submitted earlier in
    // the walk must be drained first, or it replays after the cache result (a doubled image).
    expect(glQuadBatchWriter.flushGlQuadBatchWriter).toHaveBeenCalledWith(state);
    expect((glQuadBatchWriter.flushGlQuadBatchWriter as any).mock.invocationCallOrder[0]).toBeLessThan(
      (renderGl.drawGlTextureRenderTargetResult as any).mock.invocationCallOrder[0],
    );
  });
});

describe('refreshGlRenderCache', () => {
  it('bakes the source without its own alpha, which the composite applies once', () => {
    const screen = fakeScreen();
    const cacheState = createGlCacheState(screen, screen.registries);
    const obj = createDisplayObject();
    obj.alpha = 0.5;
    refreshGlRenderCache(screen, cacheState, createRenderCache(), obj);
    expect(getRenderProxy2D(cacheState, obj)?.alpha).toBe(1);
  });

  it('bakes on the first call and allocates the target on the screen state', () => {
    const screen = fakeScreen();
    const cacheState = createGlCacheState(screen, screen.registries);
    const cache = createRenderCache();
    const obj = createDisplayObject();
    const rebaked = refreshGlRenderCache(screen, cacheState, cache, obj, { padding: 5 });
    expect(rebaked).toBe(true);
    expect(glNode2D.renderGlScene2D).toHaveBeenCalled();
    expect(screen.gl.clear).toHaveBeenCalledWith(screen.gl.COLOR_BUFFER_BIT | screen.gl.STENCIL_BUFFER_BIT);
    const target = getGlRenderCacheTarget(screen, cache);
    expect(target).not.toBeNull();
    expect(target!.width).toBe(10);
  });

  it('skips the bake under requiresInvalidation when nothing changed', () => {
    const screen = fakeScreen({ sceneGraphSyncPolicy: 'requiresInvalidation' });
    const cacheState = createGlCacheState(screen, {
      ...screen.registries,
      sceneGraphSyncPolicy: 'requiresInvalidation',
    });
    const cache = createRenderCache();
    const obj = createDisplayObject();
    refreshGlRenderCache(screen, cacheState, cache, obj, { padding: 5 });
    expect(refreshGlRenderCache(screen, cacheState, cache, obj, { padding: 5 })).toBe(false);
  });
});

describe('releaseGlRenderCache', () => {
  it('destroys and drops the target for the cache', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const target = ensureGlRenderCacheTarget(state, cache, 8, 8);
    releaseGlRenderCache(state, cache);
    expect(renderGl.destroyGlTextureRenderTarget).toHaveBeenCalledWith(target);
    expect(getGlRenderCacheTarget(state, cache)).toBeNull();
  });

  it('destroys every enumerated target when the owning state is destroyed', () => {
    const state = fakeScreen();
    ensureGlRenderCacheTarget(state, createRenderCache(), 8, 8);
    ensureGlRenderCacheTarget(state, createRenderCache(), 16, 16);
    vi.mocked(renderGl.destroyGlTextureRenderTarget).mockClear();

    renderGl.destroyGlRenderState(state);

    expect(renderGl.destroyGlTextureRenderTarget).toHaveBeenCalledTimes(2);
  });
});
