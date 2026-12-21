import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import { createRectangle } from '@flighthq/geometry/contract';
import type { MatrixLike } from '@flighthq/geometry/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import type { NodeAny, RendererData } from '@flighthq/node/contract';
import { RenderRegistryTable } from '@flighthq/render/contract';
import type { RenderProxy2D, RenderState, Scene2DRenderer } from '@flighthq/render/contract';
import { computeShapeBoundsRectangle, mapScale9ShapeCommands } from '@flighthq/shape/contract';
import type { Scale9Shape, ShapeCommandToken } from '@flighthq/shape/contract';
import { Scale9ShapeKind } from '@flighthq/shape/contract';

import type { DomRenderState } from './contract.scene2d-dom-types.ts';
import { getDomRenderStateRuntime } from './domRenderState.ts';
import { buildDomScale9Mapper } from './domScale9Mapper.ts';
import { drawDomShape } from './domShape.ts';
import { getDomShapeRasterizer } from './domShapeRasterizer.ts';
import { prepareDomElement, setDomRendererElement } from './domStyle.ts';

interface DomScale9ShapeData extends RendererData {
  canvas: HTMLCanvasElement | null;
  context: CanvasRenderingContext2D | null;
}

const _remappedCommands: ShapeCommandToken[] = [];

export function createDomScale9ShapeData(_state: RenderState, _source: NodeAny): DomScale9ShapeData {
  const out = allocateEntity<DomScale9ShapeData>();
  initializeDomScale9ShapeData(out, _state, _source);
  return out;
}

export function drawDomScale9Shape(state: DomRenderState, renderProxy: RenderProxy2D): void {
  const data = renderProxy.rendererData as DomScale9ShapeData | null;
  if (data === null) return;

  const source = renderProxy.source as Scale9Shape;
  const { commands, scale9Grid } = source.data;
  if (commands.length === 0) return;

  // A fill with no tessellated form is the registered rasterizer's job; an absent one is reported
  // rather than quietly dropping the fill.
  const rasterizer = getDomShapeRasterizer(state);
  if (rasterizer === null) {
    getDomRenderStateRuntime(state).registryMiss?.(RenderRegistryTable.ShapeRasterizer, Scale9ShapeKind);
    return;
  }

  // The grid lays out the geometry; a stroke's overhang past it keeps its authored width, so the
  // raster spans the laid-out geometry plus that overhang and is placed at the ink origin.
  const bounds = getNodeLocalBoundsRectangle(source);
  computeShapeBoundsRectangle(_fillBounds, source, 'fill');
  const mapper = buildDomScale9Mapper(_fillBounds, scale9Grid, source.scaleX, source.scaleY);
  if (mapper === null) {
    drawDomShape(state, renderProxy);
    return;
  }

  if (data.canvas === null) {
    data.canvas = document.createElement('canvas');
    data.context = data.canvas.getContext('2d');
    prepareDomElement(data.canvas);
  }

  const w = Math.max(1, Math.ceil(bounds.width - _fillBounds.width + _fillBounds.width * source.scaleX));
  const h = Math.max(1, Math.ceil(bounds.height - _fillBounds.height + _fillBounds.height * source.scaleY));

  // Backing store in device pixels, CSS box in layout units — the split every DPI-aware canvas element
  // uses, and what keeps the stripped transform below working in layout space.
  const pixelRatio = state.pixelRatio;
  data.canvas.width = Math.ceil(w * pixelRatio);
  data.canvas.height = Math.ceil(h * pixelRatio);
  data.canvas.style.width = `${w}px`;
  data.canvas.style.height = `${h}px`;

  const ctx = data.context!;
  mapScale9ShapeCommands(_remappedCommands, commands, mapper);
  ctx.setTransform(pixelRatio, 0, 0, pixelRatio, -bounds.x * pixelRatio, -bounds.y * pixelRatio);
  rasterizer(ctx, _remappedCommands, state);

  data.canvas.style.opacity = renderProxy.alpha < 1 ? String(renderProxy.alpha) : '';
  data.canvas.style.imageRendering = state.allowSmoothing ? '' : 'pixelated';
  state.applyBlendMode?.(data.canvas, renderProxy.blendMode);
  // The element sits at the ink origin of the laid-out raster, in the space with the node's scale removed.
  const t = renderProxy.transform2D;
  _placed.a = t.a;
  _placed.b = t.b;
  _placed.c = t.c;
  _placed.d = t.d;
  _placed.tx = t.tx + (t.a / source.scaleX) * bounds.x + (t.c / source.scaleY) * bounds.y;
  _placed.ty = t.ty + (t.b / source.scaleX) * bounds.x + (t.d / source.scaleY) * bounds.y;
  setStrippedDomTransform(data.canvas, _placed, source.scaleX, source.scaleY, state.roundPixels);
  setDomRendererElement(state, data.canvas);
}

export function initializeDomScale9ShapeData(
  out: EntityConstruction<DomScale9ShapeData>,
  _state: RenderState,
  _source: NodeAny,
): void {
  out.canvas = null;
  out.context = null;
}

export const domScale9ShapeRenderer: Scene2DRenderer = {
  createData: createDomScale9ShapeData,
  submit: drawDomScale9Shape,
};

function setStrippedDomTransform(
  element: HTMLElement,
  transform: Readonly<MatrixLike>,
  scaleX: number,
  scaleY: number,
  roundPixels: boolean,
): void {
  const a = scaleX !== 0 ? transform.a / scaleX : transform.a;
  const b = scaleX !== 0 ? transform.b / scaleX : transform.b;
  const c = scaleY !== 0 ? transform.c / scaleY : transform.c;
  const d = scaleY !== 0 ? transform.d / scaleY : transform.d;
  const tx = roundPixels ? Math.fround(transform.tx) : transform.tx;
  const ty = roundPixels ? Math.fround(transform.ty) : transform.ty;
  element.style.transform = `matrix(${a},${b},${c},${d},${tx},${ty})`;
}

const _fillBounds = createRectangle();
const _placed: MatrixLike = { a: 1, b: 0, c: 0, d: 1, tx: 0, ty: 0 };
