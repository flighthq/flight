import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { createMatrix, inverseMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import type { HasAppearance, NodeAny } from '@flighthq/node/contract';
import { createSignal } from '@flighthq/signals/contract';

import { registerNodeRenderer } from './renderer.ts';
import { getRenderProxyAdapter, setRenderProxyAdapter } from './renderProxyAdapter.ts';
import type { RenderCacheAdapter, NodeRenderer, RenderProxy2D, RenderState } from './types.ts';
import type { RenderCache } from './types.ts';
import { RenderCacheKind } from './types.ts';

export { RenderCacheKind };

/**
 * The render alpha a cache state bakes `source` at, so the bake leaves out the source's own alpha:
 * the cache holds the subtree at full opacity and the composite applies the node's alpha once, as
 * group opacity. Write it to the cache state's `renderAlpha` before preparing the bake. A source
 * with no positive alpha bakes at 1; it composites invisibly anyway.
 */
export function computeRenderCacheBakeAlpha(source: Readonly<HasAppearance>): number {
  return source.alpha > 0 ? 1 / source.alpha : 1;
}

export function createRenderCache(): RenderCache {
  const out = allocateEntity<RenderCache>();
  initializeRenderCache(out);
  return out;
}

export function createRenderCacheAdapter(cache: RenderCache | null = null): RenderCacheAdapter {
  const adapter = allocateEntity<RenderCacheAdapter>();
  initializeRenderCacheAdapter(adapter, cache);
  return adapter;
}

/**
 * Opts an adapter into the onPrepare signal, emitted each time the adapter is consulted
 * during the update pass — a hook for refreshing the cache lazily before it is composited.
 */
export function enableRenderCacheAdapterSignals(adapter: RenderCacheAdapter): void {
  adapter.signals ??= { onPrepare: createSignal() };
}

/**
 * Resolves the cache handle a cache renderer should composite for a render node, by reading the
 * cache adapter attached to the node's source on this state. Returns null if none is attached.
 */
export function getRenderProxyCache(state: RenderState, source: NodeAny): RenderCache | null {
  const adapter = getRenderProxyAdapter(state, source);
  return isRenderCacheAdapter(adapter) ? (adapter.cache ?? null) : null;
}

/**
 * Creates a backend-agnostic cache handle. The handle owns no resource; a backend
 * allocates and stores its own render target on the render state, keyed by this handle,
 * when the cache is first refreshed.
 */
export function initializeRenderCache(out: EntityConstruction<RenderCache>): void {
  out.kind = RenderCacheKind;
  out.transform = createMatrix();
}

/**
 * Creates an adapter that, during the render update pass, substitutes its cache handle
 * for `source` so the cached result is composited instead of the source subtree being
 * traversed. Returns null from `adapt` (renders normally) until a cache is attached.
 */
export function initializeRenderCacheAdapter(
  adapter: EntityConstruction<RenderCacheAdapter>,
  cache: RenderCache | null = null,
): void {
  // Built through allocateEntity like createRenderCache above it, so the adapter carries the standard
  // runtime slot. `adapt` closes over `adapter` rather than `this`, and the closure only runs long
  // after construction.
  adapter.cache = cache;
  adapter.signals = null as RenderCacheAdapter['signals'];
  adapter.adapt = (_state: RenderState, _source: NodeAny, node: RenderProxy2D): boolean | null => {
    adapter.signals?.onPrepare.emit(undefined);
    const attached = adapter.cache ?? null;
    if (attached === null) return null;
    // Switch the render node to the cache renderer and fold in the cache's placement
    // transform, but keep node.source as the original scene node — the appearance and
    // transform passes read node.source every (dirty) frame, and the handle is not a Node.
    // The cache renderer resolves the handle from this adapter via getRenderProxyCache.
    node.kind = RenderCacheKind;
    multiplyMatrix(node.transform2D, node.transform2D, attached.transform);
    return false;
  };
}

export function isRenderCache(source: unknown): source is RenderCache {
  return typeof source === 'object' && source !== null && (source as RenderCache).kind === RenderCacheKind;
}

export function isRenderCacheAdapter(value: unknown): value is RenderCacheAdapter {
  return (
    typeof value === 'object' &&
    value !== null &&
    typeof (value as RenderCacheAdapter).adapt === 'function' &&
    'cache' in (value as RenderCacheAdapter)
  );
}

export function registerRenderCacheNodeRenderer(state: RenderState, renderer: NodeRenderer): void {
  registerNodeRenderer(state, RenderCacheKind, renderer);
}

/**
 * Attaches `cache` to `source` on this state: subsequent renders composite the cache
 * instead of rendering the source subtree. Reuses an existing cache adapter on the source
 * if present. The cache shows nothing until it is refreshed with content.
 */
/**
 * The transform a node's own clip maps through. A cached node's transform2D carries its cache
 * placement (the bake origin, folded in by the cache adapter so the composite lands in place), but its
 * clip is authored in the node's own space, so the placement is undone first; otherwise a nonzero cache
 * origin shifts the clip by that origin mapped through the node's world transform. Any other node
 * returns its transform2D. The returned matrix is scratch storage, valid until the next call.
 */
export function resolveRenderProxyClipTransform(
  state: RenderState,
  data: Readonly<RenderProxy2D>,
  source: NodeAny,
): Readonly<Matrix> {
  if (data.kind !== RenderCacheKind) return data.transform2D;
  const cache = getRenderProxyCache(state, source);
  if (cache === null) return data.transform2D;
  inverseMatrix(_cacheInverse, cache.transform);
  multiplyMatrix(_clipTransform, data.transform2D, _cacheInverse);
  return _clipTransform;
}

export function useRenderCache(state: RenderState, source: NodeAny, cache: RenderCache): RenderCacheAdapter {
  const existing = getRenderProxyAdapter(state, source);
  if (isRenderCacheAdapter(existing)) {
    existing.cache = cache;
    return existing;
  }
  const adapter = createRenderCacheAdapter(cache);
  setRenderProxyAdapter(state, source, adapter);
  return adapter;
}

const _cacheInverse = createMatrix();
const _clipTransform = createMatrix();
