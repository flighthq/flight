// scale9-shape-radial-stroke-refused — validates that nine-slice paint mapping REFUSES what it cannot
// draw by the definition instead of approximating it. A Scale9Shape is filled with a solid colour and
// outlined with a radial gradient stroke at line scale mode 'none'. The renderer resolves that stroke's
// width from its own transform after mapping, so no outline of the right width can be built while
// mapping, and a plain stroke would keep the gradient's rings round where the grid stretches them. The
// mapping therefore leaves the stroke out, `explainScale9ShapePaint` names it in `refusedPaintKeys`, and
// the fill under it is drawn as usual.
//
// Oracle: the fill covers the panel edge to edge in all nine regions, and the band just outside the
// panel, where the outer half of the stroke would fall, is background on every side. The scene also
// asserts the explanation names the refused stroke.
//
// Discrimination: if the stroke were drawn (approximated per region, or mapped without refusal), the
// band outside the panel would carry gradient colour and fail; if the refusal dropped the fill with it,
// the panel samples would read background and fail.
import type { Bitmap } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeLineGradientStyle,
  appendShapeRectangle,
  createDisplayObject,
  createMatrix,
  createScale9Shape,
  createShapeScale9MapperFromGrid,
  explainScale9ShapePaint,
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

const FILL = [200, 120, 40];
const THICKNESS = 12;
const PAINT = createMatrix(0.1, 0, 0, 0.1, 38, 62);

declareAntialiasingPolicy('no-aa');

registerScale9ShapePaintCommands();

const { render, width } = await createFunctionalTarget({
  contextAttributes: { antialias: false },
  width: WIDTH,
  height: HEIGHT,
  background: 0x000000ff,
  kinds: [Scale9ShapeKind],
  expectedImageDescription:
    'An 800x600 opaque black field with one flat orange rectangle spanning x 100-600 and y 120-420, ' +
    'with no outline around it: the black field reaches right up to every edge of the rectangle. The ' +
    'rectangle is a 100-unit square drawn five times wider and three times taller as a nine-slice ' +
    'panel. Its radial-gradient stroke uses line scale mode none, which nine-slice paint mapping cannot ' +
    'draw by its definition, so it is refused and left out. Nothing else is drawn.',
});

const root = createDisplayObject();
const panel = createScale9Shape(GRID);
appendShapeBeginFill(panel, ((FILL[0] << 24) | (FILL[1] << 16) | (FILL[2] << 8) | 255) >>> 0);
appendShapeLineGradientStyle(panel, THICKNESS, 'radial', [0x30e060ff, 0x3040e0ff], [0, 255], PAINT, 'pad', 'rgb', 0, {
  scaleMode: 'none',
});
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
  const at = (x: number, y: number): number[] => {
    const rgb = getBitmapPixelRgb(frame, Math.round(x * s), Math.round(y * s));
    return [(rgb >> 16) & 255, (rgb >> 8) & 255, rgb & 255];
  };
  // The explanation names the refused stroke for this panel's layout.
  const mapper = createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: NATURAL, height: NATURAL },
    GRID,
    SCALE_X,
    SCALE_Y,
  );
  const explanation = mapper === null ? null : explainScale9ShapePaint(panel.data.commands, mapper);
  if (explanation === null || explanation.refusedPaintKeys.join() !== 'lineGradientStyle') {
    failures.push(`explanation does not name the refused stroke: ${JSON.stringify(explanation)}`);
  }
  // The fill covers every region, sampled clear of the edges.
  for (const fx of [0.02, 0.1, 0.5, 0.9, 0.98]) {
    for (const fy of [0.03, 0.15, 0.5, 0.85, 0.97]) {
      const actual = at(PANEL_X + PANEL_W * fx, PANEL_Y + PANEL_H * fy);
      if (actual.some((value, k) => Math.abs(value - FILL[k]) > 6)) {
        failures.push(`fill at (${fx},${fy}) is ${actual}`);
      }
    }
  }
  // Where the stroke's outer half would fall, just outside each side, the field is untouched.
  const outside = THICKNESS / 4;
  for (const f of [0.05, 0.3, 0.5, 0.7, 0.95]) {
    const probes = [
      [PANEL_X + PANEL_W * f, PANEL_Y - outside],
      [PANEL_X + PANEL_W * f, PANEL_Y + PANEL_H + outside],
      [PANEL_X - outside, PANEL_Y + PANEL_H * f],
      [PANEL_X + PANEL_W + outside, PANEL_Y + PANEL_H * f],
    ];
    for (const [x, y] of probes) {
      const actual = at(x, y);
      if (actual.some((value) => value > 8)) failures.push(`outside (${Math.round(x)},${Math.round(y)}) is ${actual}`);
    }
  }
  if (failures.length > 0) {
    throw new Error(
      `[scale9-shape-radial-stroke-refused] ${failures.length} checks fail: ${failures.slice(0, 6).join('; ')}`,
    );
  }
}
