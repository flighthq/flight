// scale9-shape-stroke-paint — validates nine-slice paint mapping for strokes: a Scale9Shape outlined with a
// 10-unit linear-gradient stroke looks as if stroked at its natural size and nine-sliced, its paint
// included, while the stroke keeps its authored thickness.
//
// Oracle: the definition itself, evaluated per pixel. For each sampled pixel inside the stroke band the
// scene inverts the nine-slice layout to the source point at natural size and evaluates the gradient
// there. Samples run along all four edges through the eight regions the outline crosses, kept away
// from the region cuts, the corners and the band's antialiased sides.
//
// Discrimination: without paint mapping (`registerScale9ShapePaintCommands` omitted) the stroke's
// gradient keeps its natural-size extent while the outline stretches, so the stretched and far
// regions read a padded end colour where the definition expects the ramp. A region transform composed in the wrong
// order shifts the ramp in every stretched region. Both fail. The gradient axis is rotated 25 degrees
// and centred off the panel centre so neither axis and no mirror symmetry hides an error, and the ramp
// is long enough that no sample pads.
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeLineGradientStyle,
  appendShapeRectangle,
  createDisplayObject,
  createMatrix,
  createScale9Shape,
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

// The linear gradient: a RAMP-unit ramp along an axis at ANGLE through CENTER, three stops.
const GRADIENT_HALF = 819.2;
const ANGLE = (25 * Math.PI) / 180;
const RAMP = 200;
const CENTER = { x: 45, y: 58 };
const STOPS = [
  { ratio: 0, rgb: [220, 40, 40] },
  { ratio: 100, rgb: [40, 200, 60] },
  { ratio: 255, rgb: [40, 60, 220] },
];
const THICKNESS = 10;
const SCALE_RAMP = RAMP / (GRADIENT_HALF * 2);
const PAINT = createMatrix(
  Math.cos(ANGLE) * SCALE_RAMP,
  Math.sin(ANGLE) * SCALE_RAMP,
  -Math.sin(ANGLE) * SCALE_RAMP,
  Math.cos(ANGLE) * SCALE_RAMP,
  CENTER.x,
  CENTER.y,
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
    'An 800x600 opaque black field with one rectangular outline, 10 px thick, centred on the rectangle ' +
    'x 100-600, y 120-420, and nothing inside it. The outline is a smooth three-colour gradient: red ' +
    'along the top-left, green through the middle, blue toward the lower right, its bands running ' +
    'diagonally at about 25 degrees from vertical. The outline belongs to a 100-unit square drawn five ' +
    'times wider and three times taller with a 20-unit frame that keeps its size, so its colour is ' +
    'stretched only along the middle 460 px of the horizontal sides and 260 px of the vertical sides and ' +
    'flows continuously across every cut, with no seam. The band keeps its 10 px thickness on every side.',
});

const root = createDisplayObject();
const panel = createScale9Shape(GRID);
appendShapeLineGradientStyle(
  panel,
  THICKNESS,
  'linear',
  STOPS.map((stop) => ((stop.rgb[0] << 24) | (stop.rgb[1] << 16) | (stop.rgb[2] << 8) | 255) >>> 0),
  STOPS.map((stop) => stop.ratio),
  PAINT,
);
appendShapeRectangle(panel, 0, 0, NATURAL, NATURAL);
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
  // Samples sit 2 px inside the band from its centreline, 8 px from cuts and corners.
  const INSET = 2;
  const MARGIN = 8;
  const check = (lx: number, ly: number): void => {
    const expected = gradientAt(unslice(lx, PANEL_W), unslice(ly, PANEL_H));
    const rgb = getBitmapPixelRgb(frame, Math.round((PANEL_X + lx) * s), Math.round((PANEL_Y + ly) * s));
    const actual = [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
    samples++;
    if (actual.some((value, k) => Math.abs(value - expected[k]) > 14)) {
      failures.push(
        `(${Math.round(PANEL_X + lx)},${Math.round(PANEL_Y + ly)}) ${actual} vs ${expected.map(Math.round)}`,
      );
    }
  };
  for (const [a0, a1] of regionSpans(PANEL_W)) {
    for (let i = 0; i < 4; i++) {
      const lx = a0 + MARGIN + ((a1 - a0 - 2 * MARGIN) * i) / 3;
      check(lx, INSET);
      check(lx, PANEL_H - INSET);
    }
  }
  for (const [a0, a1] of regionSpans(PANEL_H)) {
    for (let i = 0; i < 4; i++) {
      const ly = a0 + MARGIN + ((a1 - a0 - 2 * MARGIN) * i) / 3;
      check(INSET, ly);
      check(PANEL_W - INSET, ly);
    }
  }
  // The band keeps its authored thickness: a sample past it on the outside of the top edge is background.
  const outside = getBitmapPixelRgb(
    frame,
    Math.round((PANEL_X + PANEL_W / 2) * s),
    Math.round((PANEL_Y - THICKNESS) * s),
  );
  if ((outside & 0xffffff) !== 0) failures.push(`outside the band is ${outside.toString(16)}`);
  if (failures.length > 0) {
    throw new Error(
      `[scale9-shape-stroke-paint] ${failures.length}/${samples} samples miss the natural-size gradient: ${failures
        .slice(0, 6)
        .join('; ')}`,
    );
  }
}

// The gradient colour at natural-size point (x, y): the point in gradient space, its ramp position
// padded to [0, 1], and the stops interpolated in RGB.
function gradientAt(x: number, y: number): number[] {
  const dx = x - CENTER.x;
  const dy = y - CENTER.y;
  const along = (dx * Math.cos(ANGLE) + dy * Math.sin(ANGLE)) / SCALE_RAMP;
  const t = Math.min(1, Math.max(0, (along + GRADIENT_HALF) / (GRADIENT_HALF * 2))) * 255;
  for (let k = 0; k + 1 < STOPS.length; k++) {
    const a = STOPS[k];
    const b = STOPS[k + 1];
    if (t <= b.ratio) {
      const f = (t - a.ratio) / (b.ratio - a.ratio);
      return a.rgb.map((value, c) => value + (b.rgb[c] - value) * f);
    }
  }
  return STOPS[STOPS.length - 1].rgb;
}

// The three regions along one laid-out axis of `size` px.
function regionSpans(size: number): number[][] {
  return [
    [0, BORDER],
    [BORDER, size - BORDER],
    [size - BORDER, size],
  ];
}

// The natural-size coordinate the nine-slice layout sends to laid-out `value` along an axis of `size`.
function unslice(value: number, size: number): number {
  if (value <= BORDER) return value;
  if (value >= size - BORDER) return value - size + NATURAL;
  return BORDER + ((value - BORDER) * (NATURAL - BORDER * 2)) / (size - BORDER * 2);
}
