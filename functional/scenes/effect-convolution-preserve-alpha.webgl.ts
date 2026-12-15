import {
  webHostGl,
  appendWebSurface,
  webHostSurfaceDisplay,
  webHostWindowGeometry,
  webHostWindowLifecycle,
} from '@flighthq/host-web';
import type { Bitmap, GlEffectState, Node2D } from '@flighthq/sdk';
import {
  createGlSurface,
  glScene3DRenderPreset,
  ShapeKind,
  registerGlConvolutionEffect,
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeRectangle,
  beginGlEffectPass,
  createConvolutionEffect,
  createDisplayObject,
  getBitmapPixelRgb,
  createGlEffectState,
  createGlRenderState,
  createShape,
  glShapeRenderer,
  endGlEffectPass,
  prepareScene2DRender,
  registerNodeRenderer,
  renderGlScene2D,
  setSurfaceDisplaySize,
  createAppWindow,
  openWindow,
} from '@flighthq/sdk';
import { declareExpectedImageDescription, declareAntialiasingPolicy } from '@ft/render';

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
// rgba8 effect pipeline (the default format for color ops, so format is omitted).
const pixelRatio = window.devicePixelRatio || 1;
const appWindow = createAppWindow();
openWindow(webHostWindowLifecycle, webHostWindowGeometry, appWindow, {});
const glSurface = createGlSurface(webHostGl, appWindow, 800 * pixelRatio, 600 * pixelRatio, {
  contextAttributes: {
    alpha: false,
    antialias: false,
    preserveDrawingBuffer: true,
  },
});
if (glSurface === null) throw new Error('Failed to acquire WebGL2 context');
setSurfaceDisplaySize(webHostSurfaceDisplay, glSurface, 800, 600);
appendWebSurface(glSurface, document.body);

export const state = createGlRenderState(glSurface.context, {
  ...glScene3DRenderPreset,
  pixelRatio,
});
registerNodeRenderer(state, ShapeKind, glShapeRenderer);
const pipeline: GlEffectState = createGlEffectState(state, { sampleCount: 1 });
registerGlConvolutionEffect(state);

export const scale = pixelRatio;
export const width = 800;
export const height = 600;

const screenClear = {
  color: [0x20 / 0xff, 0x28 / 0xff, 0x30 / 0xff, 1],
  depth: 1.0,
} as const;

export function render(root: Node2D): void {
  if (!prepareScene2DRender(state, root)) return;
  const pass = beginGlEffectPass(state, pipeline, screenClear, 'srgb');
  renderGlScene2D(pass, root);
  endGlEffectPass(pass, pipeline, [
    createConvolutionEffect({
      matrix: [0, 0, 0, 0, 0.5, 0, 0, 0, 0],
      matrixX: 3,
      matrixY: 3,
      divisor: 1,
      preserveAlpha: true,
    }),
  ]);
}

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
