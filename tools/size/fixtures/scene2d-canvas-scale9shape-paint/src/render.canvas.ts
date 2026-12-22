import type { Kind } from '@flighthq/entity/contract';
import { createGradientTransformMatrix } from '@flighthq/geometry';
import { webHostCanvas } from '@flighthq/host-web';
import { addNodeChild, invalidateNodeAppearance } from '@flighthq/node';
import { withKindMapEntry } from '@flighthq/registry';
import { prepareScene2DRender, registerNodeRenderer } from '@flighthq/render';
import { createDisplayObject } from '@flighthq/scene2d';
import {
  beginCanvasRenderPass,
  createCanvasRenderState,
  createCanvasScreenRenderTarget,
  allocateEmptyCanvasRenderRegistries,
  canvasBeginGradientFill,
  canvasDrawPath,
  canvasDrawRectangle,
  canvasEndFill,
  canvasScale9ShapeRenderer,
  endCanvasRenderPass,
  renderCanvasScene2D,
} from '@flighthq/scene2d-canvas';
import type { CanvasShapeCommand } from '@flighthq/scene2d-canvas/contract';
import {
  appendShapeBeginGradientFill,
  appendShapeEndFill,
  appendShapeRectangle,
  createScale9Shape,
  registerScale9ShapePaintCommands,
  Scale9ShapeKind,
} from '@flighthq/shape';
import { createCanvasSurfaceFromNativeHandle } from '@flighthq/surface';

// REQUIRED WIRING for one nine-sliced shape with a gradient fill mapped through its regions, and nothing
// else. It is the paint-mapped twin of `scene2d-canvas-scale9shape`; the difference between the two is
// the whole cost of opting into nine-slice paint mapping, and the geometry-only twin must not move when
// this one does.
//   surface   webHostCanvas — the single Canvas surface provider, NOT the aggregate webHost.
//   renderer  Scale9ShapeKind -> canvasScale9ShapeRenderer
//   paint     registerScale9ShapePaintCommands — the one-call preset. It splits the gradient fill at the
//             grid and composes each region's transform into the gradient matrix.
//   commands  beginGradientFill, drawRectangle, drawPath, endFill. The split emits each region's piece as
//             a drawPath, so drawPath is required even though the shape records only a rectangle.
//             `canvasShapeCommandTable()` is deliberately avoided; it binds every default command plus
//             every texture command.
//   resolvers an EMPTY CanvasTextureResolvers container. The gradient samples no texture.

const canvas = document.createElement('canvas');
canvas.width = 400;
canvas.height = 300;
document.body.style.margin = '0';
document.body.appendChild(canvas);

const emptyRegistries = allocateEmptyCanvasRenderRegistries();
let shapeCommands = new Map<Kind, CanvasShapeCommand>();
for (const command of [canvasBeginGradientFill, canvasDrawPath, canvasDrawRectangle, canvasEndFill]) {
  shapeCommands = withKindMapEntry(shapeCommands, command.key, command);
}

const registry = {
  ...emptyRegistries,
  canvasShapeCommands: shapeCommands,
  nodeRenderers: withKindMapEntry(emptyRegistries.nodeRenderers, Scale9ShapeKind, canvasScale9ShapeRenderer),
};

const canvasSurface = createCanvasSurfaceFromNativeHandle(webHostCanvas, canvas);
if (canvasSurface === null) throw new Error('Failed to create Canvas surface from element.');
const screen = createCanvasScreenRenderTarget(canvasSurface);
const state = createCanvasRenderState({ ...registry, canvasHost: webHostCanvas, pixelRatio: 1 });
// What the frame is cleared to, named once: it is a per-pass value now, not a render-state field.
const screenClear = { color: [0x1a / 0xff, 0x1a / 0xff, 0x2e / 0xff, 1] } as const;

const registries = registry;
for (const [kind, renderer] of registries.nodeRenderers) {
  registerNodeRenderer(state, kind, renderer);
}

registerScale9ShapePaintCommands();

const root = createDisplayObject();
const scale9 = createScale9Shape({ height: 30, width: 40, x: 20, y: 20 });
appendShapeBeginGradientFill(
  scale9,
  'linear',
  [0xff4d67ff, 0x4d67ffff],
  [0, 255],
  createGradientTransformMatrix(80, 70, Math.PI / 6, 0, 0),
);
appendShapeRectangle(scale9, 0, 0, 80, 70);
appendShapeEndFill(scale9);
invalidateNodeAppearance(scale9);
scale9.x = 60;
scale9.y = 40;
scale9.scaleX = 2.5;
scale9.scaleY = 2;
addNodeChild(root, scale9);

prepareScene2DRender(state, root);
const pass = beginCanvasRenderPass(state, screen, screenClear);
renderCanvasScene2D(pass, root);

Reflect.set(globalThis, '__flightScene2dCanvasScale9ShapePaint', { registries, root });
endCanvasRenderPass(pass);
