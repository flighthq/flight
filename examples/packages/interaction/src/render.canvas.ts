import { webHostCanvas, webHostSurfaceDisplay } from '@flighthq/host-web/contract';
import type { LogState, Node2D } from '@flighthq/sdk';
import {
  ShapeKind,
  TextLabelKind,
  beginCanvasRenderPass,
  canvasBeginFill,
  canvasDrawCircle,
  canvasDrawRectangle,
  canvasEndFill,
  canvasLineStyle,
  canvasLineTo,
  canvasMoveTo,
  canvasScene2DRenderPreset,
  canvasShapeRenderer,
  canvasTextLabelRenderer,
  createCanvasElement,
  createCanvasRenderState,
  createCanvasScreenRenderTarget,
  createDebugState,
  createLogState,
  enableFlightDiagnostics,
  endCanvasRenderPass,
  prepareScene2DRender,
  registerCanvasShapeCommands,
  registerNodeRenderer,
  renderCanvasScene2D,
  setSurfaceDisplaySize,
} from '@flighthq/sdk';

const pixelRatio = window.devicePixelRatio || 1;
const surface = createCanvasElement(webHostCanvas, 800, 600, pixelRatio);
setSurfaceDisplaySize(webHostSurfaceDisplay, surface, 800, 600);
export const canvas = surface.context.canvas as HTMLCanvasElement;
document.body.appendChild(canvas);

export const screen = createCanvasScreenRenderTarget(surface);
export const state = createCanvasRenderState({
  ...canvasScene2DRenderPreset,
  canvasHost: webHostCanvas,
  sceneGraphSyncPolicy: 'requiresInvalidation',
});
// What the frame is cleared to, named once: it is a per-pass value now, not a render-state field.
const screenClear = { color: [0x22 / 0xff, 0x22 / 0xff, 0x33 / 0xff, 1] } as const;
// The runner publishes the page's LogState; a standalone build logs into a private one.
const logState = (window as { __flightLogState?: LogState }).__flightLogState ?? createLogState();
enableFlightDiagnostics(createDebugState(), logState, state);

registerNodeRenderer(state, ShapeKind, canvasShapeRenderer);
registerNodeRenderer(state, TextLabelKind, canvasTextLabelRenderer);
registerCanvasShapeCommands(state, [
  canvasBeginFill,
  canvasDrawCircle,
  canvasDrawRectangle,
  canvasEndFill,
  canvasLineStyle,
  canvasLineTo,
  canvasMoveTo,
]);

export const scale = pixelRatio;

export function render(root: Node2D): void {
  if (!prepareScene2DRender(state, root)) return;
  const pass = beginCanvasRenderPass(state, screen, screenClear);
  renderCanvasScene2D(pass, root);
  endCanvasRenderPass(pass);
}
