import {
  webHostWgpuContext,
  appendWebSurface,
  webHostSurfaceDisplay,
  webHostWindowGeometry,
  webHostWindowLifecycle,
} from '@flighthq/host-web';
import type { Bitmap, Node2D } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeRectangle,
  beginWgpuEffectPass,
  beginWgpuRenderPass,
  createConvolutionEffect,
  createDisplayObject,
  createShape,
  createWgpuEffectState,
  createWgpuRenderState,
  createWgpuScreenRenderTarget,
  wgpuShapeRenderer,
  endWgpuEffectPass,
  endWgpuRenderPass,
  getBitmapPixelRgb,
  prepareScene2DRender,
  registerNodeRenderer,
  renderWgpuScene2D,
  wgpuScene3DRenderPreset,
  ShapeKind,
  registerWgpuConvolutionEffect,
  createWgpuSurface,
  setSurfaceDisplaySize,
  createAppWindow,
  openWindow,
} from '@flighthq/sdk';
import { declareExpectedImageDescription, declareAntialiasingPolicy } from '@ft/render';
import { registerWgpuFunctionalTarget } from '@ft/verify';

declareAntialiasingPolicy('no-aa');

declareExpectedImageDescription(
  'An 800x600 field completely covered by a 3-by-2 grid of six flat colour blocks, each W/3 x H/2 = 266.7 x 300 ' +
    'px with no background visible anywhere — block centres at x = 133.3, 400 and 666.7 and y = 150 and 450: red, ' +
    'green and blue across the top row, then amber, magenta and cyan across the bottom. A half-weight convolution ' +
    'kernel with preserved alpha has run over the frame, so every block is clearly DARKER than its plain fill — ' +
    'roughly half as bright, the red block a deep maroon-red rather than a vivid one — while staying fully opaque. ' +
    'A grid whose colours match their raw fills, the red block still vivid, is the failure: that is the colour ' +
    'rescaled back up by the alpha ratio instead of kept as convolved. The blocks tile edge to edge with hard ' +
    'straight boundaries, each flat inside.',
);
// Wgpu render-state init is async (createWgpuRenderState returns a Promise). The effect pipeline
// runs between beginWgpuRenderPass (opens the encoder + canvas pass) and submitWgpuFrame
// (flushes it), grading the rgba8 scene target.
const pixelRatio = window.devicePixelRatio || 1;
const appWindow = createAppWindow();
openWindow(webHostWindowLifecycle, webHostWindowGeometry, appWindow, {});
const wgpuSurface = await createWgpuSurface(webHostWgpuContext, appWindow, 800 * pixelRatio, 600 * pixelRatio);
if (wgpuSurface === null) throw new Error('WebGPU is unavailable in this environment');
setSurfaceDisplaySize(webHostSurfaceDisplay, wgpuSurface, 800, 600);
appendWebSurface(wgpuSurface, document.body);
const acquisition = wgpuSurface.acquisition;

export const screen = createWgpuScreenRenderTarget(webHostWgpuContext, acquisition.device, wgpuSurface, {
  format: acquisition.format,
});
export const state = createWgpuRenderState(acquisition.device, {
  ...wgpuScene3DRenderPreset,
  format: acquisition.format,
  pixelRatio,
});
// What the frame is cleared to, named once: it is a per-pass value now, not a render-state field.
const screenClear = {
  color: [0x20 / 0xff, 0x28 / 0xff, 0x30 / 0xff, 1],
  depth: 1.0,
} as const;
registerNodeRenderer(state, ShapeKind, wgpuShapeRenderer);
const pipeline = createWgpuEffectState(state, { sampleCount: 1 });
registerWgpuConvolutionEffect(state);

export const scale = pixelRatio;
export const width = 800;
export const height = 600;

export function render(root: Node2D): void {
  if (!prepareScene2DRender(state, root)) return;
  const pass = beginWgpuRenderPass(state, screen, screenClear);
  const scenePass = beginWgpuEffectPass(pass, pipeline, screenClear);
  renderWgpuScene2D(scenePass, root);
  endWgpuEffectPass(scenePass, pipeline, [
    createConvolutionEffect({
      matrix: [0, 0, 0, 0, 0.5, 0, 0, 0, 0],
      matrixX: 3,
      matrixY: 3,
      divisor: 1,
      preserveAlpha: true,
    }),
  ]);
  endWgpuRenderPass(pass);
}

registerWgpuFunctionalTarget(state, screen, scale);

// Distinct saturated-color shapes filling the frame; the convolution runs over all of them.

const root = createDisplayObject();
root.scaleX = scale;
root.scaleY = scale;

const logicalWidth = width / scale;
const logicalHeight = height / scale;

const colors = [0xff3030ff, 0x30c040ff, 0x3060ffff, 0xffd030ff, 0xff30c0ff, 0x30d0d0ff];
const cols = 3;
const rows = 2;
const cellWidth = logicalWidth / cols;
const cellHeight = logicalHeight / rows;
for (let i = 0; i < colors.length; i++) {
  const col = i % cols;
  const row = Math.floor(i / cols);
  const shape = createShape();
  appendShapeBeginFill(shape, colors[i], 1);
  appendShapeRectangle(shape, 0, 0, cellWidth, cellHeight);
  appendShapeEndFill(shape);
  shape.x = col * cellWidth;
  shape.y = row * cellHeight;
  addNodeChild(root, shape);
}

render(root);

// The kernel is 0.5 at the centre and zero elsewhere with a divisor of 1, so each block keeps half
// of its fill while preserved alpha stays opaque. The red block (fill 0xff3030) is the probe: its
// red channel halves to about 128 in a linear target, or about 186 if the halving happens in linear
// light behind an sRGB encode; a rescale-by-alpha implementation leaves it at 255.
export function assertRender(frame: Readonly<Bitmap>): void {
  const cx = Math.round((0.5 * frame.width) / 3);
  const cy = Math.round((0.5 * frame.height) / 2);
  const rgb = getBitmapPixelRgb(frame, cx, cy);
  const r = (rgb >> 16) & 0xff;
  if (r < 100 || r > 205) {
    throw new Error(
      `[effect-convolution-preserve-alpha] red block red channel is ${r} (expected 100..205): the ` +
        `convolved colour was not kept under preserveAlpha`,
    );
  }
}
