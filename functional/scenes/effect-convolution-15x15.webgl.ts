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
  'An 800x600 dark slate field (0x202830) with one flat white square, 200 x 200 px, whose left edge is at x = 304 ' +
    'and right edge at x = 504, top at y = 200 and bottom at y = 400 — so its centre sits at (404, 300), four pixels ' +
    'right of the frame centre. Three 15x15 convolution kernels ran in sequence, each a single unit weight: the ' +
    'first moves the picture 7 px right and 7 px down, the second 7 px left and 7 px up, the third 4 px right. A ' +
    'square left edge at x = 300 is the failure where the kernels did not run; an edge at x = 312 is the failure ' +
    'where every pass ran with the last pass weights. Hard straight edges, no blur, flat inside.',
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

const screenClear = {
  color: [0x20 / 0xff, 0x28 / 0xff, 0x30 / 0xff, 1],
  depth: 1.0,
} as const;

export function render(root: Node2D): void {
  if (!prepareScene2DRender(state, root)) return;
  const pass = beginGlEffectPass(state, pipeline, screenClear, 'srgb');
  renderGlScene2D(pass, root);
  endGlEffectPass(
    pass,
    pipeline,
    kernels.map((matrix) => createConvolutionEffect({ matrix, matrixX: 15, matrixY: 15, divisor: 1 })),
  );
}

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
