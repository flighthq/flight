// scale9-shape-texture-paint — validates nine-slice paint mapping for BITMAP (texture) fills: a Scale9Shape
// filled with a repeating texture looks as if drawn at its natural size, cut into nine regions by its grid,
// and each region scaled on its own, texture included.
//
// The texture is a smooth periodic image: 32x32 texels whose red follows one cosine period across u and
// whose green follows one sine period down v. It repeats under a paint matrix that scales it 2.5 times and
// rotates it 20 degrees, with linear filtering, so the colour at any point is a continuous function of the
// point's texture coordinate and no sample sits on a hard edge.
//
// Oracle: the definition itself, evaluated per pixel. For each sampled pixel the scene inverts the
// nine-slice layout to the source point at natural size, maps it into texel space by the inverse paint
// matrix and evaluates the texture function there; that is the natural-size raster nine-sliced, at full
// resolution. Samples sit in all nine regions, away from the region seams and the outline.
//
// Discrimination: without paint mapping (`registerScale9ShapePaintCommands` omitted) the texture keeps its
// natural-size period while the geometry stretches, so the stretched regions read the wrong phase. A
// region transform composed in the wrong order shifts the phase in every stretched region. Both fail.
import { createWebImageResourceFromCanvas } from '@flighthq/host-web';
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginTextureFill,
  appendShapeEndFill,
  appendShapeRectangle,
  createDisplayObject,
  createMatrix,
  createSampler,
  createScale9Shape,
  createTexture,
  getBitmapPixelRgb,
  invalidateNodeLocalTransform,
  registerScale9ShapePaintCommands,
  Scale9ShapeKind,
} from '@flighthq/sdk';
import { createFunctionalTarget, declareAntialiasingPolicy } from '@ft/render';

const WIDTH = 800;
const HEIGHT = 600;

// Natural panel NATURAL x NATURAL with a BORDER-wide frame of fixed slices.
const NATURAL = 100;
const BORDER = 20;
const GRID = { x: BORDER, y: BORDER, width: NATURAL - BORDER * 2, height: NATURAL - BORDER * 2 };

// Laid out five times wider and three times taller.
const PANEL_X = 100;
const PANEL_Y = 120;
const SCALE_X = 5;
const SCALE_Y = 3;
const PANEL_W = NATURAL * SCALE_X;
const PANEL_H = NATURAL * SCALE_Y;

// The texture: TEXELS x TEXELS, one period per axis, placed by PAINT (scale TEXTURE_SCALE, rotation ANGLE,
// origin OFFSET).
const TEXELS = 32;
const TEXTURE_SCALE = 2.5;
const ANGLE = (20 * Math.PI) / 180;
const OFFSET = { x: 13, y: 7 };
const PAINT = createMatrix(
  Math.cos(ANGLE) * TEXTURE_SCALE,
  Math.sin(ANGLE) * TEXTURE_SCALE,
  -Math.sin(ANGLE) * TEXTURE_SCALE,
  Math.cos(ANGLE) * TEXTURE_SCALE,
  OFFSET.x,
  OFFSET.y,
);

declareAntialiasingPolicy('no-aa');

registerScale9ShapePaintCommands();

const { render, width } = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: WIDTH,
  height: HEIGHT,
  background: 0x000000ff,
  kinds: [Scale9ShapeKind],
  expectedImageDescription:
    'An 800x600 opaque black field with one rectangular panel spanning x 100-600 and y 120-420, covered ' +
    'edge to edge by soft blended patches of green, pale yellow, magenta and deep blue whose bands are ' +
    'tilted about 20 degrees: a green band across the upper middle, pale yellow toward the right, deep ' +
    'blue at the lower left and magenta along the bottom. The panel is a 100-unit square drawn five ' +
    'times wider and three times taller with a 20-unit frame that keeps its size, so the pattern is ' +
    'stretched only inside the middle 460 by 260 px and changes quickly across the 20 px strips at each ' +
    'edge; the colour flows continuously across every strip boundary with no seam. Nothing else is drawn.',
});

const texture = createTexture({
  sampler: createSampler({
    magFilter: 'linear',
    minFilter: 'linear',
    mipmaps: false,
    wrapU: 'repeat',
    wrapV: 'repeat',
  }),
  dimension: '2d',
  source: createWebImageResourceFromCanvas(buildTextureCanvas()),
});

const root = createDisplayObject();
const panel = createScale9Shape(GRID);
appendShapeBeginTextureFill(panel, texture, PAINT);
appendShapeRectangle(panel, 0, 0, NATURAL, NATURAL);
appendShapeEndFill(panel);
panel.x = PANEL_X;
panel.y = PANEL_Y;
panel.scaleX = SCALE_X;
panel.scaleY = SCALE_Y;
invalidateNodeLocalTransform(panel);
addNodeChild(root, panel);

render(root);

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / width;
  const failures: string[] = [];
  let samples = 0;
  // Five samples across each region of each axis, kept MARGIN px from seams and the outline.
  const MARGIN = 4;
  for (const [x0, x1] of regionSpans(PANEL_W)) {
    for (const [y0, y1] of regionSpans(PANEL_H)) {
      for (let i = 0; i < 5; i++) {
        for (let j = 0; j < 5; j++) {
          const lx = x0 + MARGIN + ((x1 - x0 - 2 * MARGIN) * i) / 4;
          const ly = y0 + MARGIN + ((y1 - y0 - 2 * MARGIN) * j) / 4;
          const expected = textureAt(unslice(lx, PANEL_W), unslice(ly, PANEL_H));
          const rgb = getBitmapPixelRgb(frame, Math.round((PANEL_X + lx) * s), Math.round((PANEL_Y + ly) * s));
          const actual = [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
          samples++;
          if (actual.some((value, k) => Math.abs(value - expected[k]) > 16)) {
            failures.push(
              `(${Math.round(PANEL_X + lx)},${Math.round(PANEL_Y + ly)}) ${actual} vs ${expected.map(Math.round)}`,
            );
          }
        }
      }
    }
  }
  if (failures.length > 0) {
    throw new Error(
      `[scale9-shape-texture-paint] ${failures.length}/${samples} samples miss the natural-size texture: ${failures
        .slice(0, 6)
        .join('; ')}`,
    );
  }
}

function buildTextureCanvas(): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = TEXELS;
  canvas.height = TEXELS;
  const ctx = canvas.getContext('2d')!;
  const image = ctx.createImageData(TEXELS, TEXELS);
  for (let y = 0; y < TEXELS; y++) {
    for (let x = 0; x < TEXELS; x++) {
      const rgb = texelColor(x + 0.5, y + 0.5);
      const i = (y * TEXELS + x) * 4;
      image.data[i] = Math.round(rgb[0]);
      image.data[i + 1] = Math.round(rgb[1]);
      image.data[i + 2] = Math.round(rgb[2]);
      image.data[i + 3] = 255;
    }
  }
  ctx.putImageData(image, 0, 0);
  return canvas;
}

// The three regions along one laid-out axis of `size` px.
function regionSpans(size: number): number[][] {
  return [
    [0, BORDER],
    [BORDER, size - BORDER],
    [size - BORDER, size],
  ];
}

// The texture's colour at continuous texel coordinate (u, v) in [0, TEXELS): texel centres sit at
// half-integers, so the image stores this function sampled there and linear filtering reproduces it
// between them to within a fraction of a colour step.
function texelColor(u: number, v: number): number[] {
  return [128 + 100 * Math.cos((2 * Math.PI * u) / TEXELS), 128 + 100 * Math.sin((2 * Math.PI * v) / TEXELS), 150];
}

// The texture colour at natural-size point (x, y): the point mapped into texel space by the inverse paint
// matrix, evaluated by the periodic texture function.
function textureAt(x: number, y: number): number[] {
  const det = PAINT.a * PAINT.d - PAINT.b * PAINT.c;
  const dx = x - PAINT.tx;
  const dy = y - PAINT.ty;
  const u = (PAINT.d * dx - PAINT.c * dy) / det;
  const v = (-PAINT.b * dx + PAINT.a * dy) / det;
  return texelColor(u, v);
}

// The natural-size coordinate the nine-slice layout sends to laid-out `value` along an axis of `size`.
function unslice(value: number, size: number): number {
  if (value <= BORDER) return value;
  if (value >= size - BORDER) return value - size + NATURAL;
  return BORDER + ((value - BORDER) * (NATURAL - BORDER * 2)) / (size - BORDER * 2);
}
