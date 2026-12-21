// scale9-shape-radial-paint — validates nine-slice paint mapping for RADIAL gradient fills: a Scale9Shape
// filled with a radial gradient looks as if drawn at its natural size, cut into nine regions by its grid,
// and each region scaled on its own, gradient included. Panel A carries an axis-aligned elliptical ramp;
// panel B carries the same kind of ramp rotated 30 degrees, so each region's non-uniform stretch turns its
// ellipse into a sheared one.
//
// Oracle: the definition itself, evaluated per pixel. For each sampled pixel the scene inverts the
// nine-slice layout to the source point at natural size, maps that point into gradient space and reads the
// ramp at its distance from the centre; that is the natural-size raster nine-sliced, at full resolution.
// Samples sit in all nine regions of both panels, away from the region seams and the outline.
//
// Discrimination: without paint mapping (`registerScale9ShapePaintCommands` omitted) the gradient keeps its
// natural-size extent while the geometry stretches, so the stretched regions read the padded rim colour
// where the definition expects the ramp. A region transform composed in the wrong order moves the centre
// in every stretched region. Both fail. Centres sit off the panel centre and the radii differ per axis so
// no symmetry hides an error.
import type { Bitmap, Matrix } from '@flighthq/sdk';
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

// The radial gradient: a circle of radius GRADIENT_RADIUS in gradient space, three stops.
const GRADIENT_RADIUS = 819.2;
const STOPS = [
  { ratio: 0, rgb: [240, 220, 40] },
  { ratio: 110, rgb: [220, 40, 120] },
  { ratio: 255, rgb: [30, 60, 200] },
];

// Each panel: where it is laid out, how far it stretches, and its ramp (centre, radii, rotation).
const PANELS = [
  { x: 40, y: 40, scaleX: 3.5, scaleY: 2.5, center: { x: 42, y: 57 }, radiusX: 90, radiusY: 60, angle: 0 },
  {
    x: 420,
    y: 300,
    scaleX: 3.4,
    scaleY: 2.6,
    center: { x: 55, y: 45 },
    radiusX: 85,
    radiusY: 55,
    angle: (30 * Math.PI) / 180,
  },
].map((panel) => ({ ...panel, paint: createPaint(panel.center, panel.radiusX, panel.radiusY, panel.angle) }));

declareAntialiasingPolicy('no-aa');

registerScale9ShapePaintCommands();

const { render, width } = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: WIDTH,
  height: HEIGHT,
  background: 0x000000ff,
  kinds: [Scale9ShapeKind],
  expectedImageDescription:
    'An 800x600 opaque black field with two rectangular panels, each filled edge to edge with a smooth ' +
    'three-colour radial gradient: yellow at its centre, magenta midway, blue toward the rim. Panel A ' +
    'spans x 40-390 and y 40-290 (a 100-unit square at 3.5 by 2.5); its rings are axis-aligned ellipses ' +
    'centred left of and below the panel middle. Panel B spans x 420-760 and y 300-560 (3.4 by 2.6); its ' +
    'rings are ellipses tilted 30 degrees. Each panel keeps a 20 px frame at natural size, so the rings ' +
    'are stretched only inside the middle region and keep their natural curvature across the 20 px edge ' +
    'strips; the colour flows continuously across every strip boundary with no seam. Nothing else is drawn.',
});

const root = createDisplayObject();
for (const spec of PANELS) {
  const panel = createScale9Shape(GRID);
  appendShapeBeginGradientFill(
    panel,
    'radial',
    STOPS.map((stop) => ((stop.rgb[0] << 24) | (stop.rgb[1] << 16) | (stop.rgb[2] << 8) | 255) >>> 0),
    STOPS.map((stop) => stop.ratio),
    spec.paint,
  );
  appendShapeRectangle(panel, 0, 0, NATURAL, NATURAL);
  appendShapeEndFill(panel);
  panel.x = spec.x;
  panel.y = spec.y;
  panel.scaleX = spec.scaleX;
  panel.scaleY = spec.scaleY;
  invalidateNodeLocalTransform(panel);
  addNodeChild(root, panel);
}

render(root);

export function assertRender(frame: Readonly<Bitmap>): void {
  const s = frame.width / width;
  const failures: string[] = [];
  let samples = 0;
  // Five samples across each region of each axis, kept MARGIN px from seams and the outline.
  const MARGIN = 4;
  for (const spec of PANELS) {
    const panelW = NATURAL * spec.scaleX;
    const panelH = NATURAL * spec.scaleY;
    for (const [x0, x1] of regionSpans(panelW)) {
      for (const [y0, y1] of regionSpans(panelH)) {
        for (let i = 0; i < 5; i++) {
          for (let j = 0; j < 5; j++) {
            const lx = x0 + MARGIN + ((x1 - x0 - 2 * MARGIN) * i) / 4;
            const ly = y0 + MARGIN + ((y1 - y0 - 2 * MARGIN) * j) / 4;
            const expected = gradientAt(spec.paint, unslice(lx, panelW), unslice(ly, panelH));
            const rgb = getBitmapPixelRgb(frame, Math.round((spec.x + lx) * s), Math.round((spec.y + ly) * s));
            const actual = [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
            samples++;
            if (actual.some((value, k) => Math.abs(value - expected[k]) > 14)) {
              failures.push(
                `(${Math.round(spec.x + lx)},${Math.round(spec.y + ly)}) ${actual} vs ${expected.map(Math.round)}`,
              );
            }
          }
        }
      }
    }
  }
  if (failures.length > 0) {
    throw new Error(
      `[scale9-shape-radial-paint] ${failures.length}/${samples} samples miss the natural-size gradient: ${failures
        .slice(0, 6)
        .join('; ')}`,
    );
  }
}

// The paint matrix that maps the gradient-space circle onto an ellipse of the given radii, rotated by
// `angle` and centred on `center`, in natural-size panel coordinates.
function createPaint(center: { x: number; y: number }, radiusX: number, radiusY: number, angle: number): Matrix {
  const sx = radiusX / GRADIENT_RADIUS;
  const sy = radiusY / GRADIENT_RADIUS;
  return createMatrix(
    Math.cos(angle) * sx,
    Math.sin(angle) * sx,
    -Math.sin(angle) * sy,
    Math.cos(angle) * sy,
    center.x,
    center.y,
  );
}

// The gradient colour at natural-size point (x, y): the point mapped into gradient space by the inverse
// paint matrix, its distance from the centre as a ramp position padded to [0, 1], and the stops
// interpolated in RGB.
function gradientAt(paint: Readonly<Matrix>, x: number, y: number): number[] {
  const det = paint.a * paint.d - paint.b * paint.c;
  const dx = x - paint.tx;
  const dy = y - paint.ty;
  const gx = (paint.d * dx - paint.c * dy) / det;
  const gy = (-paint.b * dx + paint.a * dy) / det;
  const t = Math.min(1, Math.hypot(gx, gy) / GRADIENT_RADIUS) * 255;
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
