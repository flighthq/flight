import { createMatrix, createRectangle, multiplyMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { computeNodeRootLocalBoundsRectangle } from '@flighthq/node/contract';
import {
  beginWgpuRenderPass,
  createWgpuOffscreenRenderState,
  createWgpuTextureRenderTarget,
  destroyWgpuRenderState,
  destroyWgpuTextureRenderTarget,
  drawWgpuTextureRenderTargetResult,
  endWgpuRenderPass,
  resizeWgpuTextureRenderTarget,
  retireWgpuTexture,
  getWgpuRenderStateRuntime,
  registerWgpuRenderStateTeardown,
  withWgpuFrameBorrow,
} from '@flighthq/render-wgpu/contract';
import type {
  WgpuDeviceState,
  WgpuRenderState,
  WgpuRenderStateOptions,
  WgpuTextureRenderTarget,
} from '@flighthq/render-wgpu/contract';
import {
  computeRenderCacheBakeAlpha,
  computeScene2DRenderTargetTransform,
  computeRenderCacheTransform,
  computeRenderTargetSize,
  getRenderProxyCache,
  noopRendererData,
  prepareScene2DRender,
  registerRenderCacheNodeRenderer,
} from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DRenderer } from '@flighthq/render/contract';
import type { RenderCache, RenderCacheRefreshOptions } from '@flighthq/render/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { renderWgpuScene2D } from './wgpuNode2D.ts';
import { flushWgpuQuadBatchWriter } from './wgpuQuadBatchWriter.ts';

/**
 * Creates an offscreen render state for baking render caches consumed by `screenState`.
 *
 * Wgpu textures and pipelines cannot cross GPU devices, so — unlike the canvas backend —
 * this offscreen state shares the owner's explicit device tier. It owns its pipeline snapshot,
 * uniform ring, frame-local batch resources, and scene-graph bookkeeping; a bounded frame borrow
 * supplies only the live presentation encoder/pass while a bake is being recorded.
 */
export function createWgpuCacheState(
  ownerState: WgpuRenderState,
  deviceState: Readonly<WgpuDeviceState>,
  options: Readonly<WgpuRenderStateOptions> = {},
): WgpuRenderState {
  const cacheState = createWgpuOffscreenRenderState(deviceState, options);
  // The explicit owner is retained only for late blend policy. Frame/resource ownership remains local,
  // and owner teardown closes this state exactly once.
  cacheState.applyBlendMode = null;
  const cacheRuntime = getWgpuRenderStateRuntime(cacheState);
  cacheRuntime.applyBlendModeParent = ownerState;
  registerWgpuRenderStateTeardown(ownerState, () => destroyWgpuRenderState(cacheState));
  return cacheState;
}

export function enableWgpuRenderCache(state: WgpuRenderState): void {
  registerRenderCacheNodeRenderer(state, wgpuRenderCacheRenderer);
}

/**
 * Allocates or resizes the texture `screenState` composites for `cache`, returning it so a
 * caller can render custom content into it directly. For engine-baked content prefer
 * refreshWgpuRenderCache.
 */
export function ensureWgpuRenderCacheTarget(
  state: WgpuRenderState,
  cache: RenderCache,
  width: number,
  height: number,
): WgpuTextureRenderTarget {
  const targets = getTargets(state);
  let target = targets.get(cache);
  if (target === undefined) {
    target = createWgpuTextureRenderTarget(state, width, height);
    targets.set(cache, target);
  } else {
    resizeWgpuTextureRenderTarget(state, target, width, height);
  }
  return target;
}

export function getWgpuRenderCacheTarget(state: WgpuRenderState, cache: RenderCache): WgpuTextureRenderTarget | null {
  return _renderCacheTargets.get(state)?.get(cache) ?? null;
}

/**
 * Bakes `source`'s subtree into its cache target using the offscreen `cacheState`, then records
 * the transform that places the result back in scene space. Returns whether a bake happened —
 * the offscreen state's own dirtiness decides it (honoring its sceneGraphSyncPolicy), so this is
 * cheap to call every frame. Because the bake runs on the shared GPU device, it can composite its
 * owned target in the owner's frame without acquiring presentation capability itself.
 */
export function refreshWgpuRenderCache(
  ownerState: WgpuRenderState,
  cacheState: WgpuRenderState,
  cache: RenderCache,
  source: Node2D,
  options?: Readonly<RenderCacheRefreshOptions>,
): boolean {
  return withWgpuFrameBorrow(ownerState, cacheState, () => {
    const padding = options?.padding ?? 0;
    const minWidth = options?.minWidth ?? 1;
    const minHeight = options?.minHeight ?? 1;

    computeNodeRootLocalBoundsRectangle(_bounds, source);
    const { width, height } = computeRenderTargetSize(_targetSize, _bounds, padding, minWidth, minHeight);

    const existing = getWgpuRenderCacheTarget(ownerState, cache);
    const resized = existing === null || existing.width !== width || existing.height !== height;
    const target = ensureWgpuRenderCacheTarget(ownerState, cache, width, height);

    computeScene2DRenderTargetTransform(_renderTransform, source, _bounds, padding, padding);
    computeRenderCacheTransform(cache.transform, _bounds, padding, padding);

    _yInvert.d = -1;
    _yInvert.ty = target.height;
    multiplyMatrix(_bakeTransform, _yInvert, _renderTransform);

    const pass = beginWgpuRenderPass(cacheState, target, { color: [0, 0, 0, 0], depth: 1.0, stencil: 0 });
    try {
      // The bake leaves out the node's own alpha; the composite applies it once, as group opacity.
      cacheState.renderAlpha = computeRenderCacheBakeAlpha(source);
      const dirty = prepareScene2DRender(cacheState, source);
      if (dirty || resized) renderWgpuScene2D(pass, source, _bakeTransform);
      return dirty || resized;
    } finally {
      endWgpuRenderPass(pass);
    }
  });
}

function drawWgpuRenderCache(state: WgpuRenderState, renderProxy: RenderProxy2D): void {
  const cache = getRenderProxyCache(state, renderProxy.source);
  if (cache === null) return;
  const target = _renderCacheTargets.get(state)?.get(cache);
  if (target === undefined) return;
  // Drain pending batched geometry before the immediate composite quad. Like every other
  // immediate-draw renderer (RichText), this bypasses the quad-batch writer; without the flush the
  // immediate quad interleaves with the un-flushed batch's instance buffer and bind-group state,
  // corrupting the pending batch rather than merely reordering it.
  flushWgpuQuadBatchWriter(state);
  // renderProxy.transform2D already carries the cache placement transform (folded in by the
  // adapter), so the target composites with an identity offset.
  drawWgpuTextureRenderTargetResult(state, renderProxy, target, _identity);
}

function getTargets(state: WgpuRenderState): Map<RenderCache, WgpuTextureRenderTarget> {
  let targets = _renderCacheTargets.get(state);
  if (targets === undefined) {
    targets = new Map();
    _renderCacheTargets.set(state, targets);
    registerWgpuRenderStateTeardown(state, destroyOwnedWgpuRenderCacheTargets);
  }
  return targets;
}

function destroyOwnedWgpuRenderCacheTargets(state: WgpuRenderState): void {
  const targets = _renderCacheTargets.get(state);
  if (targets === undefined) return;
  for (const target of targets.values()) destroyWgpuTextureRenderTarget(target);
  targets.clear();
  _renderCacheTargets.delete(state);
}

export const wgpuRenderCacheRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawWgpuRenderCache,
};

// The screen state owns each cache's target, keyed by the handle, so one handle can be
// composited by several states without the handle carrying a backend resource.
const _renderCacheTargets = new WeakMap<WgpuRenderState, Map<RenderCache, WgpuTextureRenderTarget>>();
const _bounds = createRectangle();
const _renderTransform = createMatrix() as Matrix;
const _bakeTransform = createMatrix() as Matrix;
const _targetSize = { width: 0, height: 0 };
const _yInvert = createMatrix() as Matrix;
const _identity = createMatrix() as Matrix;

export function releaseWgpuRenderCache(state: WgpuRenderState, cache: RenderCache): void {
  const targets = _renderCacheTargets.get(state);
  if (targets === undefined) return;
  const target = targets.get(cache);
  if (target === undefined) return;
  targets.delete(cache);
  // A failed bake can leave both attachments referenced by the current encoder.
  if (getWgpuRenderStateRuntime(state).commandEncoder !== null) {
    retireWgpuTexture(state, target.texture);
    retireWgpuTexture(state, target.depthStencilTexture);
  } else {
    destroyWgpuTextureRenderTarget(target);
  }
}
