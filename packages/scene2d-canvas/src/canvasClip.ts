import { resolveRenderProxyClipTransform } from '@flighthq/render/contract';
import type { Scene2DClipHooks, RenderProxy2D, RenderState } from '@flighthq/render/contract';
import type { Node2D } from '@flighthq/scene2d/contract';

import { popCanvasClipRectangle, pushCanvasClipContours, pushCanvasClipRectangle } from './canvasClipRectangle.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

// Masks RETIRED — a former mask is a path ClipRegion. Canvas realizes both clip forms with the native
// context clip (rect path or contour path), so push/pop is a uniform ctx.save()/ctx.restore() bracket
// and pop needs no per-form dispatch.
export function enableCanvasClip(state: CanvasRenderState): void {
  state.displayObjectClipHooks = canvasClipHooks;
}

const canvasClipHooks: Scene2DClipHooks = {
  finalize(state: RenderState): void {
    const s = state as CanvasRenderState;
    while (s.currentClipDepth > 0) {
      popCanvasClipRectangle(s);
      s.currentClipDepth--;
    }
  },
  popClip(state: RenderState, data: RenderProxy2D, source: Node2D): void {
    const s = state as CanvasRenderState;
    const target = data.clipDepth - (source.clip != null ? 1 : 0);
    while (s.currentClipDepth > target) {
      popCanvasClipRectangle(s);
      s.currentClipDepth--;
    }
  },
  pushClip(state: RenderState, data: RenderProxy2D, source: Node2D): void {
    const s = state as CanvasRenderState;
    const clip = source.clip;
    if (clip === null) return;
    const transform = resolveRenderProxyClipTransform(state, data, source);
    if (clip.contours === null) {
      pushCanvasClipRectangle(s, clip.rect, transform);
    } else {
      pushCanvasClipContours(s, clip.contours, clip.winding, transform);
    }
    s.currentClipDepth++;
  },
};
