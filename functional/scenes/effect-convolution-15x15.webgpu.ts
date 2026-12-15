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
  registerWgpuConvolutionEffectLargeKernel,
  createWgpuSurface,
  setSurfaceDisplaySize,
  createAppWindow,
  openWindow,
} from '@flighthq/sdk';
import { declareExpectedImageDescription, declareAntialiasingPolicy } from '@ft/render';
import { registerWgpuFunctionalTarget } from '@ft/verify';

declareAntialiasingPolicy('no-aa');

declareExpectedImageDescription(
  'An 800x600 dark slate field (0x202830) with one flat white square, 200 x 200 px, whose left edge is at x = 304 ' +
    'and right edge at x = 504, top at y = 200 and bottom at y = 400 — so its centre sits at (404, 300), four pixels ' +
    'right of the frame centre. Three 15x15 convolution kernels ran in sequence, each a single unit weight: the ' +
    'first moves the picture 7 px right and 7 px down, the second 7 px left and 7 px up, the third 4 px right. A ' +
    'square left edge at x = 300 is the failure where the kernels did not run; an edge at x = 312 is the failure ' +
    'where every pass ran with the last pass weights. Hard straight edges, no blur, flat inside.',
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
registerWgpuConvolutionEffectLargeKernel(state);

// Unit-weight 15x15 kernels: a single 1 at `index` moves the picture by the cell's offset from the centre.
function unitKernel(index: number): number[] {
  const matrix = new Array<number>(225).fill(0);
  matrix[index] = 1;
  return matrix;
}
const kernels = [unitKernel(0), unitKernel(224), unitKernel(7 * 15 + 3)];

export const scale = pixelRatio;
export const width = 800;
export const height = 600;

export function render(root: Node2D): void {
  if (!prepareScene2DRender(state, root)) return;
  const pass = beginWgpuRenderPass(state, screen, screenClear);
  const scenePass = beginWgpuEffectPass(pass, pipeline, screenClear);
  renderWgpuScene2D(scenePass, root);
  endWgpuEffectPass(
    scenePass,
    pipeline,
    kernels.map((matrix) => createConvolutionEffect({ matrix, matrixX: 15, matrixY: 15, divisor: 1 })),
  );
  endWgpuRenderPass(pass);
}

registerWgpuFunctionalTarget(state, screen, scale);

// One white square on the dark clear colour; the three kernels move it by their combined offset.
const root = createDisplayObject();
root.scaleX = scale;
root.scaleY = scale;
const square = createShape();
appendShapeBeginFill(square, 0xffffffff, 1);
appendShapeRectangle(square, 0, 0, 200, 200);
appendShapeEndFill(square);
square.x = 300;
square.y = 200;
addNodeChild(root, square);

render(root);

// Net shift is +4 px in x and 0 in y. Probes straddle each edge: a missing effect leaves the left edge
// at 300 (302 white), and every pass running with the last kernel moves it to 312 (505 white).
export function assertRender(frame: Readonly<Bitmap>): void {
  const probes: Array<[number, number, boolean]> = [
    [302, 300, false],
    [306, 300, true],
    [502, 300, true],
    [506, 300, false],
    [404, 198, false],
    [404, 202, true],
    [404, 398, true],
    [404, 402, false],
  ];
  for (const [x, y, white] of probes) {
    const rgb = getBitmapPixelRgb(frame, Math.round((x * frame.width) / 800), Math.round((y * frame.height) / 600));
    const isWhite = ((rgb >> 16) & 0xff) > 200 && ((rgb >> 8) & 0xff) > 200 && (rgb & 0xff) > 200;
    if (isWhite !== white) {
      throw new Error(
        `[effect-convolution-15x15] pixel (${x}, ${y}) is 0x${rgb.toString(16)}, expected ${white ? 'white' : 'background'}: ` +
          `the three 15x15 kernels did not each move the picture by their own weights`,
      );
    }
  }
}
