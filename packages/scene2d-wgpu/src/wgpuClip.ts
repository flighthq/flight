import { getWgpuRenderStateRuntime } from '@flighthq/render-wgpu/contract';
import type { WgpuRenderState } from '@flighthq/render-wgpu/contract';
import { resolveRenderProxyClipTransform } from '@flighthq/render/contract';
import type { RenderProxy2D, Scene2DClipHooks } from '@flighthq/render/contract';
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
      pushWgpuClipRectangle(state, clip.rect, resolveRenderProxyClipTransform(state, data, source));
      runtime.clipForms.push('rect');
    } else {
      pushWgpuClipContours(state, clip.contours, clip.winding, resolveRenderProxyClipTransform(state, data, source));
      runtime.clipForms.push('contour');
    }
  },
};
