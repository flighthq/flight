// Recipe: set up a canvas and draw a 2D scene on it.
//
// A stage is one canvas, one Canvas 2D render state and a root node. The canvas is created at the
// device pixel ratio and the root is scaled by the same ratio, so everything added under the root is
// placed in logical (CSS) pixels. Nothing draws on its own: call renderGameStage after changing the
// scene, once per frame in a game loop (see tweens.ts).
//
// In a browser:
//
//   import { webHostCanvas } from '@flighthq/host-web';
//
//   const stage = createGameStage(webHostCanvas, 480, 320, window.devicePixelRatio || 1);
//   document.body.appendChild(stage.canvas);
//   renderGameStage(stage);
import type { CanvasRenderState, CanvasScreenRenderTarget, DisplayObject, HostCanvasCapability } from '@flighthq/sdk';
import {
  beginCanvasRenderPass,
  canvasScene2DRenderPreset,
  createCanvasElement,
  createCanvasRenderState,
  createCanvasScreenRenderTarget,
  createDisplayObject,
  endCanvasRenderPass,
  invalidateNodeLocalTransform,
  prepareScene2DRender,
  renderCanvasScene2D,
} from '@flighthq/sdk';

export interface GameStage {
  readonly canvas: HTMLCanvasElement;
  readonly height: number;
  readonly pixelRatio: number;
  readonly root: DisplayObject;
  readonly screen: CanvasScreenRenderTarget;
  readonly state: CanvasRenderState;
  readonly width: number;
}

/** Creates a canvas of `width` x `height` logical pixels and the state that draws a scene into it. */
export function createGameStage(
  canvasHost: Readonly<HostCanvasCapability>,
  width: number,
  height: number,
  pixelRatio: number,
): GameStage {
  const surface = createCanvasElement(canvasHost, width, height, pixelRatio);
  // The preset registers the Canvas renderer for every built-in 2D node kind (shapes, text, bitmaps)
  // and the shape drawing commands. Register a renderer yourself only for a kind of your own.
  const state = createCanvasRenderState({ ...canvasScene2DRenderPreset, canvasHost });
  const root = createDisplayObject();
  root.scaleX = pixelRatio;
  root.scaleY = pixelRatio;
  invalidateNodeLocalTransform(root);
  return {
    canvas: surface.context.canvas as HTMLCanvasElement,
    height,
    pixelRatio,
    root,
    screen: createCanvasScreenRenderTarget(surface),
    state,
    width,
  };
}

/** Draws the stage's scene, clearing to a dark background first. Returns false when nothing was drawn. */
export function renderGameStage(stage: Readonly<GameStage>): boolean {
  if (!prepareScene2DRender(stage.state, stage.root)) return false;
  const pass = beginCanvasRenderPass(stage.state, stage.screen, { color: [0.05, 0.06, 0.08, 1] });
  renderCanvasScene2D(pass, stage.root);
  endCanvasRenderPass(pass);
  return true;
}
