import { createMatrix, inverseMatrix, multiplyMatrix } from '@flighthq/geometry/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import { getGlRenderStateRuntime } from '@flighthq/render-gl/contract';
import type { GlRenderState } from '@flighthq/render-gl/contract';
import { getRenderProxyCache, RenderCacheKind } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DClipHooks } from '@flighthq/render/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { popGlClipContours, pushGlClipContours } from './glClipContours.ts';
import { popGlClipRectangle, pushGlClipRectangle } from './glClipRectangle.ts';

// Clip support installs the unified clip hooks. Masks are RETIRED — a former mask is now a path
// ClipRegion (createClipRegionFromPath + setNode2DClip), realized by the contour stencil below.
export function enableGlClipSupport(state: GlRenderState): void {
  state.displayObjectClipHooks = webglClipHooks;
}

/** Reports why the currently bound draw framebuffer cannot realize a vector clip. */
export function explainGlVectorClip(state: GlRenderState): string | null {
  const gl = state.gl;
  return gl.getParameter(gl.STENCIL_BITS) > 0 ? null : 'GL vector clipping requires a stencil attachment';
}

const emptyClip = { x: 0, y: 0, width: 0, height: 0 };
const emptyClipTransform = createMatrix();

// A clip is realized as a scissor (rect form) or stencil-then-cover (contour form). These are
// independent hardware gates that AND together when nested. `clipForms` records each pushed clip's
// form so the depth-driven unwind un-installs the right gate.
function popOneGlClip(state: GlRenderState): void {
  const form = getGlRenderStateRuntime(state).clipForms.pop();
  if (form === 'contour') popGlClipContours(state);
  else popGlClipRectangle(state);
}

// A cached node's transform2D carries its cache placement (the bake origin, folded in by the cache
// adapter so the composite lands in place), but its clip is authored in the node's own space. Undo
// the placement before mapping the clip, or a nonzero cache origin shifts the clip by that origin
// mapped through the node's world transform.
function resolveGlClipTransform(state: RenderState, data: RenderProxy2D, source: Node2D): Readonly<Matrix> {
  if (data.kind !== RenderCacheKind) return data.transform2D;
  const cache = getRenderProxyCache(state, source);
  if (cache === null) return data.transform2D;
  inverseMatrix(_cacheInverse, cache.transform);
  multiplyMatrix(_clipTransform, data.transform2D, _cacheInverse);
  return _clipTransform;
}

const webglClipHooks: Scene2DClipHooks = {
  finalize(state: GlRenderState): void {
    const runtime = getGlRenderStateRuntime(state);
    while (runtime.clipForms.length > 0) popOneGlClip(state);
  },
  popClip(state: GlRenderState, data: RenderProxy2D, source: Node2D): void {
    const runtime = getGlRenderStateRuntime(state);
    const target = data.clipDepth - (source.clip != null ? 1 : 0);
    while (runtime.clipForms.length > target) popOneGlClip(state);
  },
  pushClip(state: GlRenderState, data: RenderProxy2D, source: Node2D): void {
    const runtime = getGlRenderStateRuntime(state);
    const clip = source.clip;
    if (clip === null) return;
    if (clip.contours === null) {
      pushGlClipRectangle(state, clip.rect, resolveGlClipTransform(state, data, source));
      runtime.clipForms.push('rect');
    } else if (explainGlVectorClip(state) !== null) {
      // Keep the same depth and unwind as the authored clip while suppressing its subtree.
      pushGlClipRectangle(state, emptyClip, emptyClipTransform);
      runtime.clipForms.push('rect');
    } else {
      pushGlClipContours(state, clip.contours, clip.winding, resolveGlClipTransform(state, data, source));
      runtime.clipForms.push('contour');
    }
  },
};

const _cacheInverse = createMatrix();
const _clipTransform = createMatrix();
