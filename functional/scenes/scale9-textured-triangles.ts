// scale9-textured-triangles — validates nine-slice (scale9Grid) rendering of a Scale9Shape whose only
// geometry is textured drawTriangles. Each renderer needs the shape's local bounds to build its slice
// mapper; a backend that cannot see the bounds of a triangle command falls back to a uniform stretch.
//
// The texture is a 60x60 image of five 12 px columns (red, green, blue, yellow, magenta). Each panel is a
// 4x4 vertex grid at 0, 12, 48, 60 (the grid lines of a scale9Grid inset 12 on every side) with UV =
// position / 60, so the outer columns sit in the border slices and the middle three in the centre. When the
// panel is sliced, the border columns stay 12 px and the middle three share the grown centre; a uniform
// stretch makes all five columns equal. Panel A reads the columns along x; panel B swaps U and V so the
// same columns run along y, which checks the other axis. The two scales differ (5 and 3) so an axis mix-up
// changes the widths.
//
// Nine-slice paint mapping is registered too. Triangles carry their paint in their texture coordinates, so
// the split leaves them whole to the vertex rule and the picture is the one drawn without it; a split that
// dropped them would leave both panels black.
import { createWebImageResourceFromCanvas } from '@flighthq/host-web';
import { canvasDrawTriangles, registerCanvasShapeCommands } from '@flighthq/scene2d-canvas/contract';
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginTextureFill,
  appendShapeDrawTriangles,
  appendShapeEndFill,
  createDisplayObject,
  createSampler,
  createScale9Shape,
  createTexture,
  getBitmapPixelRgb,
  invalidateNodeLocalTransform,
  registerScale9ShapePaintCommands,
  Scale9ShapeKind,
} from '@flighthq/sdk';
import { registerShapeDrawTriangles } from '@flighthq/shape/contract';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

const WIDTH = 800;
const HEIGHT = 600;

const NATURAL = 60;
const BORDER = 12;
const COLORS = [0xff0000, 0x00ff00, 0x0000ff, 0xffff00, 0xff00ff];
const LONG_SCALE = 5; // 60 -> 300 along the axis the columns run across
const SHORT_SCALE = 3; // 60 -> 180 on the other axis

// Panel A: columns across x, 300 wide by 180 tall. Panel B: columns down y, 180 wide by 300 tall.
const A_X = 40;
const A_Y = 150;
const B_X = 480;
const B_Y = 150;

declareAntialiasingPolicy('no-aa');
registerShapeDrawTriangles();
registerScale9ShapePaintCommands();

const { render, state, width } = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: WIDTH,
  height: HEIGHT,
  background: 0x000000ff,
  kinds: [Scale9ShapeKind],
  expectedImageDescription:
    'An 800x600 opaque black field with two striped panels. Panel A spans x 40-340 and y 150-330 and is ' +
    'cut into five vertical stripes, left to right red, green, blue, yellow, magenta. Panel B spans x ' +
    '480-660 and y 150-450 and carries the same five colours as horizontal stripes, top to bottom. The ' +
    'stripe widths are what the picture is for: in each panel the first and last stripes are 12 px thick ' +
    'and the middle three share the rest equally (92 px each in A, 92 px each in B), because the outer ' +
    'stripes lie in the nine-slice border. A uniformly stretched panel would show five equal stripes ' +
    'instead (60 px each). Colours are flat with no blending into each other or the background.',
});
registerCanvasShapeCommands(state, [canvasDrawTriangles]);

const texture = createTexture({
  sampler: createSampler({
    magFilter: 'nearest',
    minFilter: 'nearest',
    mipmaps: false,
    wrapU: 'clamp-to-edge',
    wrapV: 'clamp-to-edge',
  }),
  dimension: '2d',
  source: createWebImageResourceFromCanvas(buildColumnsCanvas()),
});

const root = createDisplayObject();
addNodeChild(root, createPanel(A_X, A_Y, LONG_SCALE, SHORT_SCALE, false));
addNodeChild(root, createPanel(B_X, B_Y, SHORT_SCALE, LONG_SCALE, true));
render(root);

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / width;
  const at = (x: number, y: number): number => getBitmapPixelRgb(frame, Math.round(x * s), Math.round(y * s));
  const long = NATURAL * LONG_SCALE;
  const short = NATURAL * SHORT_SCALE;
  // Sliced stripe edges along the long axis: 12, then three of (300 - 24) / 3 = 92, then 12.
  const middle = (long - 2 * BORDER) / 3;
  const edges = [0, BORDER, BORDER + middle, BORDER + 2 * middle, long - BORDER, long];
  for (let stripe = 0; stripe < COLORS.length; stripe++) {
    const start = edges[stripe];
    const end = edges[stripe + 1];
    // Centre of the stripe, and 4 px inside each of its edges: a uniform 60 px stripe fails the inner
    // samples of every middle stripe and the centre of both border stripes' neighbours.
    for (const offset of [start + 4, (start + end) / 2, end - 4]) {
      expectColor(at(A_X + offset, A_Y + short / 2), stripe, `panel A x+${offset}`);
      expectColor(at(B_X + short / 2, B_Y + offset), stripe, `panel B y+${offset}`);
    }
  }
}

function buildColumnsCanvas(): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = NATURAL;
  canvas.height = NATURAL;
  const ctx = canvas.getContext('2d')!;
  COLORS.forEach((color, i) => {
    ctx.fillStyle = `#${color.toString(16).padStart(6, '0')}`;
    ctx.fillRect(i * BORDER, 0, BORDER, NATURAL);
  });
  return canvas;
}

function createPanel(x: number, y: number, scaleX: number, scaleY: number, transposed: boolean) {
  const shape = createScale9Shape({
    x: BORDER,
    y: BORDER,
    width: NATURAL - 2 * BORDER,
    height: NATURAL - 2 * BORDER,
  });
  const stops = [0, BORDER, NATURAL - BORDER, NATURAL];
  const vertices: number[] = [];
  const uvs: number[] = [];
  for (const vy of stops) {
    for (const vx of stops) {
      vertices.push(vx, vy);
      if (transposed) uvs.push(vy / NATURAL, vx / NATURAL);
      else uvs.push(vx / NATURAL, vy / NATURAL);
    }
  }
  const indices: number[] = [];
  for (let row = 0; row < 3; row++) {
    for (let col = 0; col < 3; col++) {
      const a = row * 4 + col;
      indices.push(a, a + 1, a + 4, a + 1, a + 5, a + 4);
    }
  }
  appendShapeBeginTextureFill(shape, texture);
  appendShapeDrawTriangles(shape, vertices, indices, uvs);
  appendShapeEndFill(shape);
  shape.x = x;
  shape.y = y;
  shape.scaleX = scaleX;
  shape.scaleY = scaleY;
  invalidateNodeLocalTransform(shape);
  return shape;
}

function expectColor(rgb: number, stripe: number, where: string): void {
  const expected = COLORS[stripe];
  for (const shift of [16, 8, 0]) {
    if (Math.abs(((rgb >> shift) & 255) - ((expected >> shift) & 255)) > 40) {
      throw new Error(
        `[scale9-textured-triangles] ${where} should be stripe ${stripe} #${expected.toString(16).padStart(6, '0')}, got #${(rgb & 0xffffff).toString(16).padStart(6, '0')}`,
      );
    }
  }
}
