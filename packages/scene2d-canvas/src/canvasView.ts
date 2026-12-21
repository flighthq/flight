import { allocateEntity } from '@flighthq/entity/contract';
import { createMatrix } from '@flighthq/geometry/contract';
import { resizeSurface } from '@flighthq/surface/contract';
import type { HostCanvasCapability, HostSurfaceResizeCapability } from '@flighthq/surface/contract';

import { createCanvasElement } from './canvasElement.ts';
import { createCanvasRenderState, destroyCanvasRenderState } from './canvasRenderState.ts';
import { createCanvasScreenRenderTarget, disposeCanvasScreenRenderTarget } from './canvasScreenRenderTarget.ts';
import { canvasScene2DRenderPreset } from './scene2DCanvasPipeline.ts';
import type { CanvasRenderStateOptions } from './types/CanvasRenderStateOptions.ts';
import type { CanvasView } from './types/CanvasView.ts';

/**
 * Creates a canvas of width x height logical units at pixelRatio, the render state that draws into it
 * and its screen target (see CanvasView). options configures the state, the complete standard 2D
 * preset by default; its canvasHost and pixelRatio are taken from the arguments. Writes no CSS.
 *
 *   const view = createCanvasView(webHostCanvas, 480, 320, window.devicePixelRatio);
 *   setSurfaceDisplaySize(webHostSurfaceDisplay, view.surface, view.width, view.height);
 *   // each frame:
 *   prepareScene2DRender(view.state, root);
 *   const pass = beginCanvasRenderPass(view.state, view.screen, clear);
 *   renderCanvasScene2D(pass, root, view.renderTransform);
 *   endCanvasRenderPass(pass);
 */
export function createCanvasView(
  canvasHost: Readonly<HostCanvasCapability>,
  width: number,
  height: number,
  pixelRatio: number = 1,
  options: Readonly<CanvasRenderStateOptions> = canvasScene2DRenderPreset,
): CanvasView {
  const surface = createCanvasElement(canvasHost, width, height, pixelRatio);
  const out = allocateEntity<CanvasView>();
  out.height = height;
  out.pixelRatio = pixelRatio;
  (out as { renderTransform: CanvasView['renderTransform'] }).renderTransform = createMatrix(
    pixelRatio,
    0,
    0,
    pixelRatio,
    0,
    0,
  );
  (out as { screen: CanvasView['screen'] }).screen = createCanvasScreenRenderTarget(surface);
  (out as { state: CanvasView['state'] }).state = createCanvasRenderState({ ...options, canvasHost, pixelRatio });
  (out as { surface: CanvasView['surface'] }).surface = surface;
  out.width = width;
  return out;
}

// Destroys the view's render state and frees its canvas through canvasHost, the host that created it.
// The view must not be used afterwards.
export function destroyCanvasView(view: CanvasView, canvasHost: Readonly<HostCanvasCapability>): void {
  destroyCanvasRenderState(view.state);
  disposeCanvasScreenRenderTarget(view.screen);
  canvasHost.destroySurface(view.surface);
}

/**
 * Restates the view's logical size and pixel ratio: resizes the backing store through surfaceResize
 * when its rounded-up pixel size changes, and updates the screen target, the state's pixel ratio and
 * renderTransform. Called by the caller, typically on a window resize or ratio change; nothing listens
 * on its own. Writes no CSS.
 */
export function resizeCanvasView(
  view: CanvasView,
  surfaceResize: Readonly<HostSurfaceResizeCapability>,
  width: number,
  height: number,
  pixelRatio: number,
): void {
  const backingWidth = Math.ceil(width * pixelRatio);
  const backingHeight = Math.ceil(height * pixelRatio);
  const screen = view.screen;
  if (screen.width !== backingWidth || screen.height !== backingHeight) {
    resizeSurface(surfaceResize, view.surface, backingWidth, backingHeight);
    screen.width = backingWidth;
    screen.height = backingHeight;
  }
  view.height = height;
  view.pixelRatio = pixelRatio;
  view.renderTransform.a = pixelRatio;
  view.renderTransform.d = pixelRatio;
  view.state.pixelRatio = pixelRatio;
  view.width = width;
}
