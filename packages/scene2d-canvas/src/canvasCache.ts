import { createMatrix, createRectangle } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { computeNodeBoundsRectangle } from '@flighthq/node/contract';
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
import type { Scene2DRenderer, RenderProxy2D, RenderState } from '@flighthq/render/contract';
import type { RenderCache, RenderCacheRefreshOptions } from '@flighthq/render/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { renderCanvasScene2D } from './canvasNode2D.ts';
import { beginCanvasRenderPass, endCanvasRenderPass } from './canvasRenderPass.ts';
import {
  createCanvasRenderState,
  destroyCanvasRenderState,
  registerCanvasRenderStateTeardown,
  setCanvasGlobalAlpha,
} from './canvasRenderState.ts';
import { getCanvasHost } from './canvasRenderSurface.ts';
import {
  createCanvasTextureRenderTarget,
  destroyCanvasTextureRenderTarget,
  resizeCanvasTextureRenderTarget,
} from './canvasTextureRenderTarget.ts';
import { setCanvasTransform } from './canvasTransform.ts';
import type { CanvasRenderOptions } from './types/CanvasRenderOptions.ts';
import type { CanvasRenderRegistries, CanvasRenderState } from './types/CanvasRenderState.ts';
import type { CanvasTextureRenderTarget } from './types/CanvasRenderTarget.ts';
import type { CanvasTextureResolvers } from './types/CanvasTextureResolver.ts';

/**
 * Creates a dedicated offscreen render state for baking render caches consumed by
 * `screenState`. It copies the screen state's renderers and propagates the settings that
 * affect rendering (pixel ratio, sync policy, rounding, smoothing, appearance hooks) so a
 * baked subtree looks the same offscreen as it would on screen — but keeps its own render
 * node map, adapter map, and frame counter, so baking never touches the screen state.
 */
export function createCanvasCacheState(
  ownerState: CanvasRenderState,
  registry: Readonly<CanvasRenderRegistries>,
  canvasTextureResolvers: CanvasTextureResolvers,
  options: Partial<CanvasRenderOptions> = {},
): CanvasRenderState {
  const cacheState = createCanvasOffscreenRenderState(registry, canvasTextureResolvers, options);
  registerCanvasRenderStateTeardown(ownerState, () => destroyCanvasRenderState(cacheState));
  return cacheState;
}

/**
 * Creates an independent offscreen pipeline whose Canvas targets remain owned by `screenState`.
 * Renderers and policy registrations are creation-time snapshots; traversal/proxy state and host
 * canvases remain independent.
 */
export function createCanvasOffscreenRenderState(
  registry: Readonly<CanvasRenderRegistries>,
  canvasTextureResolvers: CanvasTextureResolvers,
  options: Partial<CanvasRenderOptions> = {},
): CanvasRenderState {
  return createCanvasRenderState({ ...registry, canvasTextureResolvers, ...options });
}

export function destroyCanvasRenderCacheTarget(state: CanvasRenderState, cache: RenderCache): void {
  // Explicitly collapses the offscreen canvas backing this cache's render target so the browser
  // can reclaim its compositor/GPU memory immediately, rather than waiting for GC. After calling
  // this, the target is invalid.
  const targets = getTargets(state);
  const target = targets.get(cache);
  if (target !== undefined) {
    destroyCanvasTextureRenderTarget(target);
    targets.delete(cache);
  }
}

export function enableCanvasRenderCache(state: RenderState): void {
  registerRenderCacheNodeRenderer(state, canvasRenderCacheRenderer);
}

/**
 * Allocates or resizes the render target `screenState` composites for `cache`, returning it
 * so a caller can draw custom content into `target.context` directly (for example a filtered
 * image). For engine-baked content prefer refreshCanvasRenderCache.
 */
export function ensureCanvasRenderCacheTarget(
  state: CanvasRenderState,
  cache: RenderCache,
  width: number,
  height: number,
): CanvasTextureRenderTarget {
  const canvasHost = getCanvasHost(state);
  const targets = getTargets(state);
  let target = targets.get(cache);
  if (target === undefined) {
    target = createCanvasTextureRenderTarget(canvasHost, width, height);
    targets.set(cache, target);
  } else {
    resizeCanvasTextureRenderTarget(target, width, height);
  }
  return target;
}

export function getCanvasRenderCacheTarget(
  state: CanvasRenderState,
  cache: RenderCache,
): CanvasTextureRenderTarget | null {
  return _renderCacheTargets.get(state)?.get(cache) ?? null;
}

/**
 * Bakes `source`'s subtree into its cache target using the offscreen `cacheState`, then
 * records the transform that places the result back in scene space. The bake runs on the
 * offscreen state, so it neither substitutes the cache into itself nor disturbs the screen
 * state's render nodes — no adapter suppression needed.
 *
 * Returns whether a bake actually happened: the offscreen state's own dirtiness decides it
 * (honoring its sceneGraphSyncPolicy), so this is cheap to call every frame — it redraws only
 * when the subtree changed or the target was resized. The target is owned by the screen state
 * (keyed by the handle), never by the handle, so one handle can be composited by several states.
 */
export function refreshCanvasRenderCache(
  ownerState: CanvasRenderState,
  cacheState: CanvasRenderState,
  cache: RenderCache,
  source: Node2D,
  options?: Readonly<RenderCacheRefreshOptions>,
): boolean {
  const padding = options?.padding ?? 0;
  const minWidth = options?.minWidth ?? 1;
  const minHeight = options?.minHeight ?? 1;

  computeNodeBoundsRectangle(_bounds, source, source);
  const { width, height } = computeRenderTargetSize(_targetSize, _bounds, padding, minWidth, minHeight);

  const existing = getCanvasRenderCacheTarget(ownerState, cache);
  // A canvas resize clears its pixels, so a resized target must be redrawn even if the
  // subtree itself is unchanged.
  const resized = existing === null || existing.width !== width || existing.height !== height;
  const target = ensureCanvasRenderCacheTarget(ownerState, cache, width, height);

  computeScene2DRenderTargetTransform(_renderTransform, source, _bounds, padding, padding);
  computeRenderCacheTransform(cache.transform, _bounds, padding, padding);

  // The bake is an ordinary pass into the cache target: begin installs its context and resets
  // compositing, and end restores whatever the caller was drawing through.
  const pass = beginCanvasRenderPass(cacheState, target);
  try {
    cacheState.renderAlpha = computeRenderCacheBakeAlpha(source);
    const dirty = prepareScene2DRender(cacheState, source);
    if (dirty || resized) {
      pass.context.clearRect(0, 0, target.canvas.width, target.canvas.height);
      renderCanvasScene2D(pass, source, _renderTransform);
    }
    return dirty || resized;
  } finally {
    endCanvasRenderPass(pass);
  }
}

export function releaseCanvasRenderCache(state: CanvasRenderState, cache: RenderCache): void {
  const targets = _renderCacheTargets.get(state);
  const target = targets?.get(cache);
  if (target === undefined) return;
  destroyCanvasTextureRenderTarget(target);
  targets!.delete(cache);
}

function drawCanvasRenderCache(state: RenderState, renderProxy: RenderProxy2D): void {
  const cache = getRenderProxyCache(state, renderProxy.source);
  if (cache === null) return;
  const canvasState = state as CanvasRenderState;
  const target = getTargets(canvasState).get(cache);
  if (target === undefined) return;
  // renderProxy.transform2D already carries the cache placement transform (folded in by the
  // adapter), so the cached canvas composites at the origin. The bake left out the node's own
  // alpha, so the composite applies the node's whole alpha once, as group opacity.
  setCanvasTransform(canvasState, canvasState.context, renderProxy.transform2D);
  setCanvasGlobalAlpha(canvasState, renderProxy.alpha);
  canvasState.context.drawImage(target.canvas, 0, 0);
}

function getTargets(state: CanvasRenderState): Map<RenderCache, CanvasTextureRenderTarget> {
  let targets = _renderCacheTargets.get(state);
  if (targets === undefined) {
    targets = new Map();
    _renderCacheTargets.set(state, targets);
    registerCanvasRenderStateTeardown(state, destroyOwnedCanvasRenderCacheTargets);
  }
  return targets;
}

function destroyOwnedCanvasRenderCacheTargets(state: CanvasRenderState): void {
  const targets = _renderCacheTargets.get(state);
  if (targets === undefined) return;
  for (const target of targets.values()) destroyCanvasTextureRenderTarget(target);
  targets.clear();
  _renderCacheTargets.delete(state);
}

export const canvasRenderCacheRenderer: Scene2DRenderer = {
  createData: noopRendererData,
  submit: drawCanvasRenderCache,
};

// The screen state owns each cache's target, keyed by the handle, so one handle can be
// composited by several states without the handle carrying a backend resource.
const _renderCacheTargets = new WeakMap<CanvasRenderState, Map<RenderCache, CanvasTextureRenderTarget>>();
const _bounds = createRectangle();
const _renderTransform = createMatrix() as Matrix;
const _targetSize = { width: 0, height: 0 };
