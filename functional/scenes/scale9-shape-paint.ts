// scale9-shape-paint — validates nine-slice paint mapping: a Scale9Shape filled with a linear gradient
// looks as if drawn at its natural size, cut into nine regions by its grid, and each region scaled on its
// own, gradient included.
//
// Oracle: the definition itself, evaluated per pixel. For each sampled pixel the scene inverts the
// nine-slice layout to the source point at natural size and evaluates the gradient there; that is the
// natural-size raster nine-sliced, at full resolution. Samples sit in all nine regions, away from the
// region seams and the antialiased outline.
//
// Discrimination: without paint mapping (`registerScale9ShapePaintCommands` omitted) the gradient keeps
// its natural-size extent while the geometry stretches, so the stretched middle and far regions read a
// padded end colour where the definition expects the ramp. A region transform composed in the wrong
// order shifts the ramp in every stretched region. Both fail. The gradient axis is rotated 25 degrees
// and centred off the panel centre so neither axis and no mirror symmetry hides an error, and the ramp
// is long enough that no sample pads.
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginGradientFill,
  appendShapeEndFill,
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
    'An 800x600 opaque black field with one rectangular panel spanning x 100-600 and y 120-420, filled ' +
    'edge to edge with a smooth three-colour gradient: red at the top-left, green through the middle, ' +
    'blue toward the lower right, its bands running diagonally at about 25 degrees from vertical. The ' +
    'panel is a 100-unit square drawn five times wider and three times taller with a 20-unit frame that ' +
    'keeps its size, so the gradient is stretched only inside the middle 460 by 260 px and keeps its ' +
    'natural steepness across the 20 px strips at each edge; the colour flows continuously across every ' +
    'strip boundary with no seam. Nothing else is drawn.',
});

const root = createDisplayObject();
const panel = createScale9Shape(GRID);
appendShapeBeginGradientFill(
  panel,
  'linear',
  STOPS.map((stop) => ((stop.rgb[0] << 24) | (stop.rgb[1] << 16) | (stop.rgb[2] << 8) | 255) >>> 0),
  STOPS.map((stop) => stop.ratio),
  PAINT,
);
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
          const expected = gradientAt(unslice(lx, PANEL_W), unslice(ly, PANEL_H));
          const rgb = getBitmapPixelRgb(frame, Math.round((PANEL_X + lx) * s), Math.round((PANEL_Y + ly) * s));
          const actual = [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
          samples++;
          if (actual.some((value, k) => Math.abs(value - expected[k]) > 14)) {
            failures.push(`(${Math.round(PANEL_X + lx)},${Math.round(PANEL_Y + ly)}) ${actual} vs ${expected}`);
          }
        }
      }
    }
  }
  if (failures.length > 0) {
    throw new Error(
      `[scale9-shape-paint] ${failures.length}/${samples} samples miss the natural-size gradient: ${failures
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
