import { EntityRuntimeKey } from '@flighthq/entity/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import { addNodeChild } from '@flighthq/node/contract';
import { createWgpuDeviceState, createWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import * as renderWgpu from '@flighthq/render-wgpu/contract';
import type {
  WgpuBuffer,
  WgpuCanvasContext,
  WgpuCommandEncoder,
  WgpuDevice,
  WgpuQuadMaterialRenderer,
  WgpuRenderState,
  WgpuTexture,
  WgpuTextureFormat,
  WgpuTextureRenderTarget,
  WgpuTextureView,
} from '@flighthq/render-wgpu/contract';
import {
  createRenderCache,
  createRenderState,
  enableColorAdjustmentGuards,
  getColorAdjustmentUnsupportedGuard,
  getRenderProxy2D,
  RenderCacheKind,
  useRenderCache,
  getRenderStateRuntime,
  registerNodeRenderer,
} from '@flighthq/render/contract';
import type { RenderRootGuard } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';
import { appendShapeRectangle, createShape, registerDefaultShapeBoundsCommands } from '@flighthq/shape/contract';
import { describe, expect, it } from 'vitest';

import type {
  WgpuColorAdjustmentMaterialFeature,
  WgpuColorAdjustmentMaterialFeatureGuard,
} from './contract.scene2d-wgpu-types.ts';
import {
  createWgpuCacheState,
  wgpuRenderCacheRenderer,
  enableWgpuRenderCache,
  ensureWgpuRenderCacheTarget,
  getWgpuRenderCacheTarget,
  refreshWgpuRenderCache,
  releaseWgpuRenderCache,
} from './wgpuCache.ts';
import * as wgpuNode2D from './wgpuNode2D.ts';
import * as wgpuQuadBatchWriter from './wgpuQuadBatchWriter.ts';

// The GPU render-target lifecycle (@flighthq/render-wgpu) and the two local collaborators
// ./wgpuQuadBatchWriter and ./wgpuNode2D are stubbed so cache orchestration can be unit-tested without a
// real GPU pipeline: createWgpuTextureRenderTarget returns a plain descriptor, and the composite, batch-flush
// and subtree-render calls become spies for the call and ordering assertions below.
beforeEach(() => {
  vi.spyOn(wgpuQuadBatchWriter, 'flushWgpuQuadBatchWriter').mockImplementation((() => {}) as never);

  const beginWgpuFrameSpy = vi.spyOn(renderWgpu, 'beginWgpuFrame').mockImplementation(((state: WgpuRenderState) => {
    renderWgpu.getWgpuRenderStateRuntime(state).commandEncoder = {} as WgpuCommandEncoder;
  }) as never);
  const submitWgpuFrameSpy = vi.spyOn(renderWgpu, 'submitWgpuFrame').mockImplementation(((state: WgpuRenderState) => {
    renderWgpu.getWgpuRenderStateRuntime(state).commandEncoder = null;
  }) as never);
  vi.spyOn(renderWgpu, 'beginWgpuRenderPass').mockImplementation((() => {}) as never);
  vi.spyOn(renderWgpu, 'createWgpuOffscreenRenderState').mockImplementation(((deviceState: any, options: any = {}) => {
    const state = createRenderState({
      allowSmoothing: options.imageSmoothingEnabled ?? true,
      pixelRatio: options.pixelRatio ?? 1,
      roundPixels: options.roundPixels ?? false,
      sceneGraphSyncPolicy: options.sceneGraphSyncPolicy,
    }) as WgpuRenderState;
    const runtime = renderWgpu.createWgpuRenderStateRuntime(deviceState, options);
    Object.assign(state, {
      applyBlendMode: null,
      device: deviceState.device,
      deviceState,
      format: options.format ?? 'bgra8unorm',
      registries: runtime.registries,
    });
    state[EntityRuntimeKey] = runtime;
    Object.assign(runtime, {
      commandEncoder: null,
      currentBlendMode: null,
      currentMaskDepth: 0,
      currentRenderTarget: null,
      depthStencilTexture: null,
      particleInstanceBuffer: null,
      quadBatchWriterBufferPool: [],
      renderPass: null,
      retiredBuffers: [],
      retiredTextures: [],
      surfaceAntialiasTexture: null,
      uniformBuffer: { destroy: vi.fn() } as unknown as WgpuBuffer,
      uniformData: new Float32Array(0),
      uniformOffset: 0,
    });
    return state;
  }) as never);
  vi.spyOn(renderWgpu, 'createWgpuTextureRenderTarget').mockImplementation(
    ((_state: unknown, width: number, height: number): WgpuTextureRenderTarget => ({
      [EntityRuntimeKey]: undefined,
      bindings: new Map(),
      colorAttachments: 1,
      context: null,
      mipLevelCount: 1,
      colorSpace: 'srgb',
      depthStencilTexture: {} as WgpuTexture,
      depthStencilView: {} as WgpuTextureView,
      texture: {} as WgpuTexture,
      view: {} as WgpuTextureView,
      format: 'bgra8unorm',
      sampleCount: 1,
      width,
      height,
    })) as never,
  );
  vi.spyOn(renderWgpu, 'destroyWgpuTextureRenderTarget').mockImplementation((() => {}) as never);
  vi.spyOn(renderWgpu, 'drawWgpuTextureRenderTargetResult').mockImplementation((() => {}) as never);
  vi.spyOn(renderWgpu, 'endWgpuRenderPass').mockImplementation((() => {}) as never);
  vi.spyOn(renderWgpu, 'resizeWgpuTextureRenderTarget').mockImplementation(((
    _state: unknown,
    target: WgpuTextureRenderTarget,
    width: number,
    height: number,
  ) => {
    target.width = width;
    target.height = height;
  }) as never);
  vi.spyOn(renderWgpu, 'withWgpuFrameBorrow').mockImplementation(((
    owner: WgpuRenderState,
    borrower: WgpuRenderState,
    callback: () => unknown,
  ) => {
    const ownerRuntime = renderWgpu.getWgpuRenderStateRuntime(owner);
    const borrowerRuntime = renderWgpu.getWgpuRenderStateRuntime(borrower);
    const ownsFrame = ownerRuntime.commandEncoder === null;
    if (ownsFrame) beginWgpuFrameSpy(owner);
    borrowerRuntime.commandEncoder = ownerRuntime.commandEncoder;
    try {
      return callback();
    } finally {
      borrowerRuntime.commandEncoder = null;
      if (ownsFrame) submitWgpuFrameSpy(owner);
    }
  }) as never);
  vi.spyOn(wgpuNode2D, 'renderWgpuScene2D').mockImplementation((() => {}) as never);
});

afterEach(() => vi.restoreAllMocks());

function fakeScreen(options = {}): WgpuRenderState {
  const state = createRenderState(options) as unknown as WgpuRenderState;
  const device = {} as WgpuDevice;
  const deviceState = renderWgpu.createWgpuDeviceState(device);
  const runtime = renderWgpu.createWgpuRenderStateRuntime(deviceState);
  Object.assign(state, {
    context: {} as WgpuCanvasContext,
    device,
    deviceState,
    format: 'bgra8unorm' as WgpuTextureFormat,
    registries: runtime.registries,
    surface: { height: 600, width: 800 },
  });
  state[EntityRuntimeKey] = runtime;
  runtime.commandEncoder = null;
  runtime.currentBlendMode = null;
  return state;
}

function createCacheState(screen: WgpuRenderState): WgpuRenderState {
  return createWgpuCacheState(screen, screen.deviceState, {
    ...renderWgpu.getWgpuRenderStateRuntime(screen).registries,
    format: screen.format,
    imageSmoothingEnabled: screen.allowSmoothing,
    pixelRatio: screen.pixelRatio,
    roundPixels: screen.roundPixels,
    sceneGraphSyncPolicy: screen.sceneGraphSyncPolicy,
  });
}

function makeCacheNode(source: unknown): any {
  return { source, kind: RenderCacheKind, transform2D: createMatrix(), alpha: 1, blendMode: null };
}

describe('createWgpuCacheState', () => {
  it('does not destroy a uniform buffer owned by the screen state', () => {
    const screen = fakeScreen();
    const destroyUniformBuffer = vi.fn();
    const screenRuntime = renderWgpu.getWgpuRenderStateRuntime(screen);
    screenRuntime.uniformBuffer = { destroy: destroyUniformBuffer } as unknown as WgpuBuffer;
    screenRuntime.quadBatchWriterBufferPool = [];

    const cacheState = createCacheState(screen);
    renderWgpu.destroyWgpuRenderState(cacheState);

    expect(destroyUniformBuffer).not.toHaveBeenCalled();
  });

  it('does not retain the device tier when an owned cache state is left undisposed', () => {
    const screen = fakeScreen();
    const screenRuntime = renderWgpu.getWgpuRenderStateRuntime(screen);
    const teardown = vi.fn();
    screenRuntime.context.teardowns.push(teardown);
    screenRuntime.quadBatchWriterBufferPool = [];

    createCacheState(screen);
    renderWgpu.destroyWgpuRenderState(screen);

    expect(teardown).toHaveBeenCalledOnce();
  });

  it('resolves late screen blend-mode wiring explicitly until locally overridden', () => {
    const screen = fakeScreen();
    screen.applyBlendMode = null;
    const cacheState = createCacheState(screen);
    const screenHook = vi.fn();
    const laterScreenHook = vi.fn();
    const cacheHook = vi.fn();

    expect(cacheState.applyBlendMode).toBeNull();
    expect(Object.getOwnPropertyDescriptor(cacheState, 'applyBlendMode')?.get).toBeUndefined();
    expect(renderWgpu.resolveWgpuApplyBlendMode(cacheState)).toBeNull();
    screen.applyBlendMode = screenHook;
    expect(cacheState.applyBlendMode).toBeNull();
    expect(renderWgpu.resolveWgpuApplyBlendMode(cacheState)).toBe(screenHook);

    cacheState.applyBlendMode = cacheHook;
    screen.applyBlendMode = laterScreenHook;
    expect(renderWgpu.resolveWgpuApplyBlendMode(cacheState)).toBe(cacheHook);
  });

  it('copies renderers and shares the GPU device but keeps its own node map', () => {
    const screen = fakeScreen();
    const resolver = vi.fn();
    const colorAdjustmentFeature: WgpuColorAdjustmentMaterialFeature = {
      fragmentShaderChunk: '',
      matrixFragmentShaderChunk: '',
      record: vi.fn(),
      resolveFlush: vi.fn(() => null),
    };
    const colorAdjustmentFeatureGuard: WgpuColorAdjustmentMaterialFeatureGuard = vi.fn();
    const renderRootGuard: RenderRootGuard = vi.fn();
    const screenRuntime = renderWgpu.getWgpuRenderStateRuntime(screen);
    screenRuntime.registries.colorAdjustments = resolver;
    screenRuntime.registries.colorAdjustmentFeature = colorAdjustmentFeature;
    screenRuntime.registries.colorAdjustmentFeatureGuard = colorAdjustmentFeatureGuard;
    screenRuntime.registries.renderRootGuard = renderRootGuard;
    enableColorAdjustmentGuards(screen, null);
    enableWgpuRenderCache(screen);
    const cacheState = createCacheState(screen);
    expect(renderWgpu.getWgpuRenderStateRuntime(cacheState).registries.nodeRenderers.get(RenderCacheKind)).toEqual(
      wgpuRenderCacheRenderer,
    );
    expect((cacheState as any).device).toBe((screen as any).device);
    expect(renderWgpu.getWgpuRenderStateRuntime(cacheState).renderProxyMap).not.toBe(
      renderWgpu.getWgpuRenderStateRuntime(screen).renderProxyMap,
    );
    expect(renderWgpu.getWgpuRenderStateRuntime(cacheState).registries.colorAdjustments).toBe(
      screenRuntime.registries.colorAdjustments,
    );
    expect(renderWgpu.getWgpuRenderStateRuntime(cacheState).registries.colorAdjustmentFeature).toBe(
      screenRuntime.registries.colorAdjustmentFeature,
    );
    const cacheRuntime = renderWgpu.getWgpuRenderStateRuntime(cacheState);
    expect(cacheRuntime.registries.colorAdjustmentFeatureGuard).toBe(
      screenRuntime.registries.colorAdjustmentFeatureGuard,
    );
    const sharedColorFeatureGuard = cacheRuntime.registries.colorAdjustmentFeatureGuard;
    screenRuntime.registries.colorAdjustmentFeatureGuard = undefined;
    expect(cacheRuntime.registries.colorAdjustmentFeatureGuard).toBe(sharedColorFeatureGuard);
    expect(cacheRuntime.registries.colorAdjustmentUnsupportedGuard).toBe(
      screenRuntime.registries.colorAdjustmentUnsupportedGuard,
    );
    expect(getColorAdjustmentUnsupportedGuard(cacheState)).not.toBeNull();
    const sharedUnsupportedGuard = cacheRuntime.registries.colorAdjustmentUnsupportedGuard;
    screenRuntime.registries.colorAdjustmentUnsupportedGuard = undefined;
    expect(getColorAdjustmentUnsupportedGuard(screen)).toBeNull();
    expect(cacheRuntime.registries.colorAdjustmentUnsupportedGuard).toBe(sharedUnsupportedGuard);
    expect(getColorAdjustmentUnsupportedGuard(cacheState)).not.toBeNull();
    expect(cacheRuntime.registries.renderRootGuard).toBe(screenRuntime.registries.renderRootGuard);
    expect(cacheRuntime.registries.renderRootGuard).toBe(renderRootGuard);
    const sharedRootGuard = cacheRuntime.registries.renderRootGuard;
    screenRuntime.registries.renderRootGuard = undefined;
    expect(screenRuntime.registries.renderRootGuard).toBeUndefined();
    expect(cacheRuntime.registries.renderRootGuard).toBe(sharedRootGuard);
    expect(cacheRuntime.registries.renderRootGuard).toBe(renderRootGuard);
  });

  it('shares persistent registration snapshots through a distinct aggregate and then diverges', () => {
    const screen = fakeScreen();
    const first: WgpuQuadMaterialRenderer = { instanceFloatCount: 0, getShaderModule: vi.fn() };
    const replacement: WgpuQuadMaterialRenderer = { instanceFloatCount: 0, getShaderModule: vi.fn() };
    renderWgpu.registerWgpuQuadMaterialRenderer(screen, 'acme.Material', first);

    const cacheState = createCacheState(screen);
    const screenRuntime = renderWgpu.getWgpuRenderStateRuntime(screen);
    const cacheRuntime = renderWgpu.getWgpuRenderStateRuntime(cacheState);
    expect(cacheRuntime.registries).not.toBe(screenRuntime.registries);
    expect(cacheRuntime.registries.colorAdjustments).toBe(screenRuntime.registries.colorAdjustments);
    expect(cacheRuntime.registries.compressedTextureDecoder).toBe(screenRuntime.registries.compressedTextureDecoder);
    expect(cacheRuntime.registries.compressedTextureUpload).toBe(screenRuntime.registries.compressedTextureUpload);
    expect(cacheRuntime.registries.customMaterialShaders).not.toBe(screenRuntime.registries.customMaterialShaders);
    expect(cacheRuntime.registries.materialRenderers).not.toBe(screenRuntime.registries.materialRenderers);
    expect(cacheRuntime.registries.effects).not.toBe(screenRuntime.registries.effects);
    expect(cacheRuntime.registries.shapeRasterizer).toBe(screenRuntime.registries.shapeRasterizer);
    expect(cacheRuntime.registries.strokeTessellator).toBe(screenRuntime.registries.strokeTessellator);
    expect(cacheRuntime.registries.textureResolvers).not.toBe(screenRuntime.registries.textureResolvers);
    expect(cacheRuntime.registries.velocityWriters).not.toBe(screenRuntime.registries.velocityWriters);
    expect(renderWgpu.getWgpuQuadMaterialRenderer(cacheState, 'acme.Material')).toBe(first);

    renderWgpu.registerWgpuQuadMaterialRenderer(screen, 'acme.Material', replacement);

    expect(renderWgpu.getWgpuQuadMaterialRenderer(screen, 'acme.Material')).toBe(replacement);
    expect(renderWgpu.getWgpuQuadMaterialRenderer(cacheState, 'acme.Material')).toBe(first);
  });
});

describe('enableWgpuRenderCache', () => {
  it('registers the renderer for the render cache kind', () => {
    const state = fakeScreen();
    enableWgpuRenderCache(state);
    expect(renderWgpu.getWgpuRenderStateRuntime(state).registries.nodeRenderers.get(RenderCacheKind)).toEqual(
      wgpuRenderCacheRenderer,
    );
  });
});

describe('ensureWgpuRenderCacheTarget', () => {
  it('creates a target sized to the request', () => {
    const state = fakeScreen();
    const target = ensureWgpuRenderCacheTarget(state, createRenderCache(), 64, 32);
    expect(target.width).toBe(64);
    expect(target.height).toBe(32);
  });

  it('reuses and resizes the same target on subsequent calls', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const first = ensureWgpuRenderCacheTarget(state, cache, 64, 32);
    const second = ensureWgpuRenderCacheTarget(state, cache, 16, 16);
    expect(second).toBe(first);
    expect(second.width).toBe(16);
  });

  it('keeps targets isolated per state for the same handle', () => {
    const stateA = fakeScreen();
    const stateB = fakeScreen();
    const cache = createRenderCache();
    expect(ensureWgpuRenderCacheTarget(stateA, cache, 8, 8)).not.toBe(ensureWgpuRenderCacheTarget(stateB, cache, 8, 8));
  });

  it('enumerates and destroys every owned target during state teardown', () => {
    const state = fakeScreen();
    const runtime = renderWgpu.getWgpuRenderStateRuntime(state);
    runtime.quadBatchWriterBufferPool = [];
    const firstCache = createRenderCache();
    const secondCache = createRenderCache();
    const first = ensureWgpuRenderCacheTarget(state, firstCache, 8, 8);
    const second = ensureWgpuRenderCacheTarget(state, secondCache, 16, 16);

    renderWgpu.destroyWgpuRenderState(state);

    expect(renderWgpu.destroyWgpuTextureRenderTarget).toHaveBeenCalledWith(first);
    expect(renderWgpu.destroyWgpuTextureRenderTarget).toHaveBeenCalledWith(second);
    expect(getWgpuRenderCacheTarget(state, firstCache)).toBeNull();
    expect(getWgpuRenderCacheTarget(state, secondCache)).toBeNull();
  });
});

describe('getWgpuRenderCacheTarget', () => {
  it('returns null before a target is allocated', () => {
    expect(getWgpuRenderCacheTarget(fakeScreen(), createRenderCache())).toBeNull();
  });

  it('returns the allocated target', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const target = ensureWgpuRenderCacheTarget(state, cache, 8, 8);
    expect(getWgpuRenderCacheTarget(state, cache)).toBe(target);
  });
});

describe('refreshWgpuRenderCache', () => {
  it('bakes the source without its own alpha, which the composite applies once', () => {
    const screen = fakeScreen();
    const cacheState = createCacheState(screen);
    const obj = createDisplayObject();
    obj.alpha = 0.5;
    refreshWgpuRenderCache(screen, cacheState, createRenderCache(), obj);
    expect(getRenderProxy2D(cacheState, obj)?.alpha).toBe(1);
  });

  it('opens and submits a standalone frame when called outside the visible frame', () => {
    const screen = fakeScreen();
    const cacheState = createCacheState(screen);
    refreshWgpuRenderCache(screen, cacheState, createRenderCache(), createDisplayObject(), { padding: 5 });
    expect(renderWgpu.beginWgpuFrame).toHaveBeenCalledWith(screen);
    expect(renderWgpu.submitWgpuFrame).toHaveBeenCalledWith(screen);
    expect(renderWgpu.getWgpuRenderStateRuntime(screen).commandEncoder).toBeNull();
  });

  it('records into an active application frame without submitting it', () => {
    const screen = fakeScreen();
    const encoder = {} as WgpuCommandEncoder;
    renderWgpu.getWgpuRenderStateRuntime(screen).commandEncoder = encoder;
    const cacheState = createCacheState(screen);
    vi.mocked(renderWgpu.beginWgpuFrame).mockClear();
    vi.mocked(renderWgpu.submitWgpuFrame).mockClear();
    refreshWgpuRenderCache(screen, cacheState, createRenderCache(), createDisplayObject(), { padding: 5 });
    expect(renderWgpu.beginWgpuFrame).not.toHaveBeenCalled();
    expect(renderWgpu.submitWgpuFrame).not.toHaveBeenCalled();
    expect(renderWgpu.getWgpuRenderStateRuntime(screen).commandEncoder).toBe(encoder);
  });

  it('bakes on the first call and allocates the target on the screen state', () => {
    const screen = fakeScreen();
    const cacheState = createCacheState(screen);
    const cache = createRenderCache();
    const obj = createDisplayObject();
    const rebaked = refreshWgpuRenderCache(screen, cacheState, cache, obj, { padding: 5 });
    expect(rebaked).toBe(true);
    expect(wgpuNode2D.renderWgpuScene2D).toHaveBeenCalled();
    const target = getWgpuRenderCacheTarget(screen, cache);
    expect(target).not.toBeNull();
    expect(target!.width).toBe(10);
  });

  it('sizes a rotated cached subtree in the cached root coordinate system', () => {
    registerDefaultShapeBoundsCommands();
    const screen = fakeScreen();
    const cacheState = createCacheState(screen);
    const cache = createRenderCache();
    const root = createDisplayObject();
    const child = createShape();
    appendShapeRectangle(child, 0, 0, 40, 10);
    root.rotation = 45;
    child.x = 20;
    addNodeChild(root, child);

    refreshWgpuRenderCache(screen, cacheState, cache, root);

    const target = getWgpuRenderCacheTarget(screen, cache)!;
    expect(target.width).toBe(40);
    expect(target.height).toBe(10);
  });

  it('skips the bake under requiresInvalidation when nothing changed', () => {
    const screen = fakeScreen({ sceneGraphSyncPolicy: 'requiresInvalidation' });
    const cacheState = createCacheState(screen);
    const cache = createRenderCache();
    const obj = createDisplayObject();
    refreshWgpuRenderCache(screen, cacheState, cache, obj, { padding: 5 });
    expect(refreshWgpuRenderCache(screen, cacheState, cache, obj, { padding: 5 })).toBe(false);
  });
});

describe('releaseWgpuRenderCache', () => {
  it('destroys and drops the target for the cache', () => {
    const state = fakeScreen();
    const cache = createRenderCache();
    const target = ensureWgpuRenderCacheTarget(state, cache, 8, 8);
    releaseWgpuRenderCache(state, cache);
    expect(renderWgpu.destroyWgpuTextureRenderTarget).toHaveBeenCalledWith(target);
    expect(getWgpuRenderCacheTarget(state, cache)).toBeNull();
  });
});

describe('wgpuRenderCacheRenderer', () => {
  it('registers wgpuRenderCacheRenderer under RenderCacheKind', () => {
    const state = createRegistrationTestState();
    registerNodeRenderer(state, RenderCacheKind, wgpuRenderCacheRenderer);
    expect(getRenderStateRuntime(state).registries.nodeRenderers.get(RenderCacheKind)).toBe(wgpuRenderCacheRenderer);
  });

  it('does nothing when no cache is attached to the source', () => {
    const state = fakeScreen();
    wgpuRenderCacheRenderer.submit(state, makeCacheNode(createDisplayObject()));
    expect(renderWgpu.drawWgpuTextureRenderTargetResult).not.toHaveBeenCalled();
  });

  it('composites the cache target attached to the source node', () => {
    const state = fakeScreen();
    const obj = createDisplayObject();
    const cache = createRenderCache();
    useRenderCache(state, obj, cache);
    const target = ensureWgpuRenderCacheTarget(state, cache, 16, 16);
    wgpuRenderCacheRenderer.submit(state, makeCacheNode(obj));
    expect(renderWgpu.drawWgpuTextureRenderTargetResult).toHaveBeenCalledWith(
      state,
      expect.anything(),
      target,
      expect.anything(),
    );
  });

  it('flushes pending batched geometry before the immediate composite', () => {
    const state = fakeScreen();
    const obj = createDisplayObject();
    const cache = createRenderCache();
    useRenderCache(state, obj, cache);
    ensureWgpuRenderCacheTarget(state, cache, 16, 16);
    wgpuRenderCacheRenderer.submit(state, makeCacheNode(obj));
    // The composite draws an immediate quad outside the quad-batch writer; geometry submitted earlier in
    // the walk must be drained first, or the immediate quad interleaves with the un-flushed batch's
    // instance buffer and bind-group state and corrupts it.
    expect(wgpuQuadBatchWriter.flushWgpuQuadBatchWriter).toHaveBeenCalledWith(state);
    expect((wgpuQuadBatchWriter.flushWgpuQuadBatchWriter as any).mock.invocationCallOrder[0]).toBeLessThan(
      (renderWgpu.drawWgpuTextureRenderTargetResult as any).mock.invocationCallOrder[0],
    );
  });
});

function createRegistrationTestState(): WgpuRenderState {
  const state = {} as WgpuRenderState;
  state[EntityRuntimeKey] = createWgpuRenderStateRuntime(createWgpuDeviceState({} as WgpuDevice));
  return state;
}
