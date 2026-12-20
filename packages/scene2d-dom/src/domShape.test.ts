import { registerNodeRenderer } from '@flighthq/render/contract';
import { getOrCreateRenderProxy2D } from '@flighthq/render/contract';
import { canvasShapeCommands, registerCanvasShapeCommands } from '@flighthq/scene2d-canvas/contract';
import {
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeLineStyle,
  appendShapeLineTo,
  appendShapeMoveTo,
  appendShapeRectangle,
  createShape,
} from '@flighthq/shape/contract';
import { ShapeKind } from '@flighthq/shape/contract';

import { createDomRenderState, getDomRenderStateRuntime } from './domRenderState.ts';
import { domMorphShapeRenderer, domShapeRenderer, drawDomShape, initializeDomShapeData } from './domShape.ts';
import { registerDomShapeRasterizer } from './domShapeRasterizer.ts';

const noopRasterizer = (): void => {};

function makeState() {
  const container = document.createElement('div');
  const state = createDomRenderState(container);
  registerCanvasShapeCommands(state, canvasShapeCommands);
  registerDomShapeRasterizer(state, noopRasterizer);
  registerNodeRenderer(state, ShapeKind, domShapeRenderer);
  return state;
}

function drawGetEl(state: ReturnType<typeof makeState>, drawFn: () => void): HTMLElement | null {
  getDomRenderStateRuntime(state).domCurrentElement = null;
  drawFn();
  return getDomRenderStateRuntime(state).domCurrentElement;
}

describe('domShapeRenderer', () => {
  it('has submit, and createData', () => {
    expect(typeof domShapeRenderer.submit).toBe('function');
    expect(typeof domShapeRenderer.createData).toBe('function');
  });

  it('provides the MorphShape renderer alias', () => {
    expect(domMorphShapeRenderer).toBe(domShapeRenderer);
  });
});

describe('drawDomShape', () => {
  it('does not produce an element when commands array is empty', () => {
    const state = makeState();
    const shape = createShape();
    const renderProxy = getOrCreateRenderProxy2D(state, shape);

    const el = drawGetEl(state, () => drawDomShape(state, renderProxy));

    expect(el).toBeNull();
  });

  it('produces a canvas element when the shape has draw commands', () => {
    const state = makeState();
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeRectangle(shape, 0, 0, 50, 50);
    appendShapeEndFill(shape);
    const renderProxy = getOrCreateRenderProxy2D(state, shape);

    const el = drawGetEl(state, () => drawDomShape(state, renderProxy));

    expect(el).not.toBeNull();
    expect(el!.tagName).toBe('CANVAS');
    expect((el as HTMLCanvasElement).width).toBe(50);
  });

  it('sizes its production canvas from the paired stroke contribution', () => {
    const state = makeState();
    const shape = createShape();
    appendShapeLineStyle(shape, 30, 0xffffffff, {
      pixelHinting: false,
      scaleMode: 'normal',
      caps: 'none',
      joints: 'miter',
      miterLimit: 6,
    });
    appendShapeMoveTo(shape, -110, -110);
    appendShapeLineTo(shape, 0, 0);
    appendShapeLineTo(shape, 110, -110);
    const renderProxy = getOrCreateRenderProxy2D(state, shape);

    const canvas = drawGetEl(state, () => drawDomShape(state, renderProxy)) as HTMLCanvasElement;

    expect(canvas.height).toBeGreaterThan(143);
  });

  it('sets canvas size to at least 1x1 for zero-size shapes', () => {
    const state = makeState();
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeRectangle(shape, 0, 0, 0, 0);
    appendShapeEndFill(shape);
    const renderProxy = getOrCreateRenderProxy2D(state, shape);

    const canvas = drawGetEl(state, () => drawDomShape(state, renderProxy)) as HTMLCanvasElement;
    expect(canvas.width).toBeGreaterThanOrEqual(1);
    expect(canvas.height).toBeGreaterThanOrEqual(1);
  });

  it('reuses the same canvas element across multiple draws', () => {
    const state = makeState();
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff0000ff);
    appendShapeRectangle(shape, 0, 0, 40, 40);
    appendShapeEndFill(shape);
    const renderProxy = getOrCreateRenderProxy2D(state, shape);

    const firstCanvas = drawGetEl(state, () => drawDomShape(state, renderProxy));
    const secondCanvas = drawGetEl(state, () => drawDomShape(state, renderProxy));

    expect(firstCanvas).toBe(secondCanvas);
  });
});
describe('initializeDomShapeData', () => {
  it('is the construction initializer of createDomShapeData', () => {
    expect(typeof initializeDomShapeData).toBe('function');
  });
});
