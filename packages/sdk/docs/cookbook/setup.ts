// Recipe: set up a canvas and draw a 2D scene on it.
//
// A stage is one canvas view and a root node. The view is created once with the logical size and the
// device pixel ratio: the canvas backing store is sized at that ratio, and the view's render transform
// scales logical units to its pixels. The root itself stays unscaled, so everything under it, and every
// pointer position, is in logical (CSS) pixels. Nothing draws on its own: call renderGameStage after
// changing the scene, once per frame in a game loop (see tweens.ts).
//
// The view writes no CSS. Show it at its logical size with setSurfaceDisplaySize, or fit it to a
// container on every resize with fitWebSurfaceCanvas from @flighthq/host-web.
//
// In a browser:
//
//   import { webHostCanvas, webHostSurfaceDisplay } from '@flighthq/host-web';
//
//   const stage = createGameStage(webHostCanvas, 480, 320, window.devicePixelRatio || 1);
//   setSurfaceDisplaySize(webHostSurfaceDisplay, stage.view.surface, stage.view.width, stage.view.height);
//   document.body.appendChild(stage.canvas);
//   renderGameStage(stage);
import type { CanvasView, DisplayObject, HostCanvasCapability } from '@flighthq/sdk';
import {
  beginCanvasRenderPass,
  createCanvasView,
  createDisplayObject,
  endCanvasRenderPass,
  prepareScene2DRender,
  renderCanvasScene2D,
} from '@flighthq/sdk';

export interface GameStage {
  readonly canvas: HTMLCanvasElement;
  readonly root: DisplayObject;
  readonly view: CanvasView;
}

/** Creates a canvas of `width` x `height` logical pixels at `pixelRatio` and the state that draws into it. */
export function createGameStage(
  canvasHost: Readonly<HostCanvasCapability>,
  width: number,
  height: number,
  pixelRatio: number,
): GameStage {
  // The view's state comes with the standard 2D preset: the Canvas renderer for every built-in 2D node
  // kind (shapes, text, bitmaps) and the shape drawing commands. Register a renderer yourself only for a
  // kind of your own.
  const view = createCanvasView(canvasHost, width, height, pixelRatio);
  return {
    canvas: view.screen.canvas,
    root: createDisplayObject(),
    view,
  };
}

/** Draws the stage's scene, clearing to a dark background first. Returns false when nothing was drawn. */
export function renderGameStage(stage: Readonly<GameStage>): boolean {
  const view = stage.view;
  if (!prepareScene2DRender(view.state, stage.root)) return false;
  const pass = beginCanvasRenderPass(view.state, view.screen, { color: [0.05, 0.06, 0.08, 1] });
  renderCanvasScene2D(pass, stage.root, view.renderTransform);
  endCanvasRenderPass(pass);
  return true;
}
