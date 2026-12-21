import { createVector2, matrixTransformPointXY } from '@flighthq/geometry/contract';
import { addNodeChild } from '@flighthq/node/contract';
import { prepareScene2DRender } from '@flighthq/render/contract';
import { createDisplayObject } from '@flighthq/scene2d/contract';
import { appendShapeBeginFill, appendShapeEndFill, appendShapeRectangle, createShape } from '@flighthq/shape/contract';
import { createCanvasSurfaceFromNativeHandle, getSurfaceHandle } from '@flighthq/surface/contract';
import type { HostCanvasCapability, HostSurfaceResizeCapability, Surface } from '@flighthq/surface/contract';

import { renderCanvasScene2D } from './canvasNode2D.ts';
import { beginCanvasRenderPass, endCanvasRenderPass } from './canvasRenderPass.ts';
import { getCanvasRenderStateRuntime } from './canvasRenderState.ts';
import { canvasTestHost } from './canvasTestSupport.ts';
import { createCanvasView, destroyCanvasView, resizeCanvasView } from './canvasView.ts';
import { canvasScene2DRenderPreset } from './scene2DCanvasPipeline.ts';

describe('createCanvasView', () => {
  it('sizes the backing store at the ratio, rounding a fractional size up', () => {
    const view = createCanvasView(canvasTestHost, 101, 51, 1.5);
    const canvas = getSurfaceHandle(view.surface) as HTMLCanvasElement;
    expect([canvas.width, canvas.height]).toEqual([152, 77]);
    expect([view.screen.width, view.screen.height]).toEqual([152, 77]);
    expect([view.width, view.height, view.pixelRatio]).toEqual([101, 51, 1.5]);
  });

  it('states the ratio once: the state and the render transform take it from the view', () => {
    const view = createCanvasView(canvasTestHost, 480, 320, 2);
    expect(view.state.pixelRatio).toBe(2);
    const out = createVector2();
    matrixTransformPointXY(out, view.renderTransform, 10, 20);
    expect([out.x, out.y]).toEqual([20, 40]);
  });

  it('writes no CSS size', () => {
    const view = createCanvasView(canvasTestHost, 480, 320, 2);
    expect((getSurfaceHandle(view.surface) as HTMLCanvasElement).style.cssText).toBe('');
  });

  it('configures the state with the standard 2D preset by default', () => {
    const view = createCanvasView(canvasTestHost, 10, 10);
    const registries = getCanvasRenderStateRuntime(view.state).registries;
    for (const kind of canvasScene2DRenderPreset.nodeRenderers.keys()) {
      expect([kind, registries.nodeRenderers.has(kind)]).toEqual([kind, true]);
    }
  });

  it('draws an unscaled root at logical position times the ratio', () => {
    for (const ratio of [1, 1.5, 2]) {
      const { host, transforms } = createRecordingCanvasHost();
      const view = createCanvasView(host, 101, 51, ratio);
      const root = createDisplayObject();
      const shape = createShape();
      shape.x = 10;
      shape.y = 20;
      appendShapeBeginFill(shape, 0xff0000ff);
      appendShapeRectangle(shape, 0, 0, 4, 4);
      appendShapeEndFill(shape);
      addNodeChild(root, shape);
      prepareScene2DRender(view.state, root);
      const pass = beginCanvasRenderPass(view.state, view.screen);
      renderCanvasScene2D(pass, root, view.renderTransform);
      endCanvasRenderPass(pass);
      expect([ratio, root.scaleX, root.scaleY]).toEqual([ratio, 1, 1]);
      expect(transforms).toContainEqual([ratio, 0, 0, ratio, 10 * ratio, 20 * ratio]);
    }
  });
});

describe('destroyCanvasView', () => {
  it('frees the canvas through the host that created it', () => {
    const view = createCanvasView(canvasTestHost, 10, 10, 2);
    const canvas = getSurfaceHandle(view.surface) as HTMLCanvasElement;
    destroyCanvasView(view, canvasTestHost);
    expect([canvas.width, canvas.height]).toEqual([0, 0]);
    expect([view.screen.width, view.screen.height]).toEqual([0, 0]);
  });
});

describe('resizeCanvasView', () => {
  it('resizes the backing store, target, state ratio and render transform together', () => {
    const view = createCanvasView(canvasTestHost, 100, 50, 1);
    const resized: number[][] = [];
    const surfaceResize = createRecordingSurfaceResize(resized);
    resizeCanvasView(view, surfaceResize, 101, 51, 1.25);
    expect(resized).toEqual([[127, 64]]);
    expect([view.screen.width, view.screen.height]).toEqual([127, 64]);
    expect([view.width, view.height, view.pixelRatio, view.state.pixelRatio]).toEqual([101, 51, 1.25, 1.25]);
    expect([view.renderTransform.a, view.renderTransform.d]).toEqual([1.25, 1.25]);
  });

  it('leaves the backing store alone when the rounded size is unchanged', () => {
    const view = createCanvasView(canvasTestHost, 100, 50, 2);
    const resized: number[][] = [];
    resizeCanvasView(view, createRecordingSurfaceResize(resized), 99.9, 49.9, 2);
    expect(resized).toEqual([]);
    expect([view.width, view.height]).toEqual([99.9, 49.9]);
  });

  it('writes no CSS size', () => {
    const view = createCanvasView(canvasTestHost, 100, 50, 1);
    resizeCanvasView(view, createRecordingSurfaceResize([]), 200, 100, 2);
    expect((getSurfaceHandle(view.surface) as HTMLCanvasElement).style.cssText).toBe('');
  });
});

// A canvas host whose contexts record every setTransform and accept every other call.
function createRecordingCanvasHost(): { host: HostCanvasCapability; transforms: number[][] } {
  const transforms: number[][] = [];
  const context = new Proxy({} as Record<string | symbol, unknown>, {
    get(target, key) {
      if (key in target) return target[key];
      if (key === 'setTransform') return (...args: number[]) => transforms.push(args);
      if (key === 'getTransform') return () => new DOMMatrix();
      if (key === 'measureText') return () => ({ width: 0 });
      return () => undefined;
    },
    set(target, key, value) {
      target[key] = value;
      return true;
    },
  }) as unknown as CanvasRenderingContext2D;
  const host: HostCanvasCapability = {
    ...canvasTestHost,
    acquire: (surface: Readonly<Surface>) => {
      Object.defineProperty(context, 'canvas', { configurable: true, value: getSurfaceHandle(surface) });
      return context;
    },
    createSurface: (width: number, height: number) => {
      const canvas = document.createElement('canvas');
      canvas.width = width;
      canvas.height = height;
      return createCanvasSurfaceFromNativeHandle(host, canvas);
    },
  };
  return { host, transforms };
}

function createRecordingSurfaceResize(resized: number[][]): HostSurfaceResizeCapability {
  return {
    resize: (surface: Readonly<Surface>, width: number, height: number) => {
      const canvas = getSurfaceHandle(surface) as HTMLCanvasElement;
      canvas.width = width;
      canvas.height = height;
      resized.push([width, height]);
    },
  };
}
