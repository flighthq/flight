import { createMatrix, inverseMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { getRenderProxyCache, RenderCacheKind } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DClipHooks } from '@flighthq/render/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { popWgpuClipContours, pushWgpuClipContours } from './wgpuClipContours.ts';
import { popWgpuClipRectangle, pushWgpuClipRectangle } from './wgpuClipRectangle.ts';

// Masks RETIRED — a former mask is a path ClipRegion. Clip = scissor (rect) or stencil-then-cover
// (contour); independent gates that AND when nested. `runtime.clipForms` records each clip's form for unwind.
export function enableWgpuClipSupport(state: WgpuRenderState): void {
  state.displayObjectClipHooks = webgpuClipHooks;
}

function popOneWgpuClip(state: WgpuRenderState): void {
  const runtime = getWgpuRenderStateRuntime(state);
  const form = runtime.clipForms.pop();
  if (form === 'contour') popWgpuClipContours(state);
  else popWgpuClipRectangle(state); // pops its own scissor stack; clipForms tracks the count
}

// A cached node's transform2D carries its cache placement (the bake origin, folded in by the cache
// adapter so the composite lands in place), but its clip is authored in the node's own space. Undo
// the placement before mapping the clip, or a nonzero cache origin shifts the clip by that origin
// mapped through the node's world transform.
function resolveWgpuClipTransform(state: RenderState, data: RenderProxy2D, source: Node2D): Readonly<Matrix> {
  if (data.kind !== RenderCacheKind) return data.transform2D;
  const cache = getRenderProxyCache(state, source);
  if (cache === null) return data.transform2D;
  inverseMatrix(_cacheInverse, cache.transform);
  multiplyMatrix(_clipTransform, data.transform2D, _cacheInverse);
  return _clipTransform;
}

const webgpuClipHooks: Scene2DClipHooks = {
  finalize(state: WgpuRenderState): void {
    const runtime = getWgpuRenderStateRuntime(state);
    while (runtime.clipForms.length > 0) popOneWgpuClip(state);
  },
  popClip(state: WgpuRenderState, data: RenderProxy2D, source: Node2D): void {
    const runtime = getWgpuRenderStateRuntime(state);
    const target = data.clipDepth - (source.clip != null ? 1 : 0);
    while (runtime.clipForms.length > target) popOneWgpuClip(state);
  },
  pushClip(state: WgpuRenderState, data: RenderProxy2D, source: Node2D): void {
    const runtime = getWgpuRenderStateRuntime(state);
    const clip = source.clip;
    if (clip === null) return;
    if (clip.contours === null) {
      pushWgpuClipRectangle(state, clip.rect, resolveWgpuClipTransform(state, data, source));
      runtime.clipForms.push('rect');
    } else {
      pushWgpuClipContours(state, clip.contours, clip.winding, resolveWgpuClipTransform(state, data, source));
      runtime.clipForms.push('contour');
    }
  },
};

const _cacheInverse = createMatrix();
const _clipTransform = createMatrix();
