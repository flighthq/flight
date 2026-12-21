import { createSurfaceFit } from '@flighthq/surface/contract';
import type { SurfaceFitMode } from '@flighthq/surface/contract';

import { createWebInputIngressSource, getWebCoalescedPointerEvents } from './webInputIngress.ts';
import { fitWebSurfaceCanvas } from './webSurfaceFit.ts';
import { createWebSurfaceFromElement } from './webSurfaceHandle.ts';

describe('fitWebSurfaceCanvas', () => {
  it('places a letterboxed canvas with an explicit absolute CSS box', () => {
    const canvas = createBackedCanvas(550, 400, 2);
    const out = createSurfaceFit();
    expect(fitWebSurfaceCanvas(out, createWebSurfaceFromElement(canvas), 2, 1100, 600, 'contain')).toBe(true);
    expect(out).toEqual({ height: 600, scale: 1.5, width: 825, x: 137.5, y: 0 });
    expect(canvas.style.position).toBe('absolute');
    expect([canvas.style.left, canvas.style.top, canvas.style.width, canvas.style.height]).toEqual([
      '137.5px',
      '0px',
      '825px',
      '600px',
    ]);
  });

  it('fits the backing store in logical units, so a rounded-up backing keeps exact logical scale', () => {
    // 101 x 51 logical at ratio 1.5 is 151.5 x 76.5 device pixels, rounded up to 152 x 77.
    const canvas = createBackedCanvas(101, 51, 1.5);
    expect([canvas.width, canvas.height]).toEqual([152, 77]);
    const out = createSurfaceFit();
    fitWebSurfaceCanvas(out, createWebSurfaceFromElement(canvas), 1.5, 400, 300, 'contain');
    expect(out.scale).toBeCloseTo(400 / (152 / 1.5), 12);
    expect(out.width).toBeCloseTo(400, 10);
  });

  // Rendering puts logical point L at backing pixel L * ratio (the view transform), and the browser shows
  // the backing store stretched over the CSS box. A pointer pressed where that pixel is displayed must
  // arrive at L, for every fit, ratio and rounded backing size.
  for (const [ratio, width, height] of [
    [2, 550, 400],
    [1.5, 101, 51],
    [1.25, 333, 177],
  ] as const) {
    for (const mode of ['contain', 'cover'] as const) {
      it(`delivers pointers where logical points render under ${mode} at ratio ${ratio}`, () => {
        const page = layOutFittedCanvas(width, height, ratio, 640, 360, mode);
        for (const [x, y] of [
          [0, 0],
          [width / 3, height / 5],
          [width - 0.5, height - 0.5],
        ]) {
          const clientX = page.left + ((x * ratio) / page.canvas.width) * page.fit.width;
          const clientY = page.top + ((y * ratio) / page.canvas.height) * page.fit.height;
          const [deliveredX, deliveredY] = deliverPointer(page.canvas, ratio, clientX, clientY);
          expect(deliveredX).toBeCloseTo(x, 9);
          expect(deliveredY).toBeCloseTo(y, 9);
        }
      });
    }
  }

  it('maps the container corner under cover to the cropped logical offset', () => {
    // 400 x 200 logical at ratio 2 covering 300 x 300: scale 1.5, so 600 x 300 CSS with 150px cropped at
    // each side. The container's top-left corner shows logical (100, 0).
    const page = layOutFittedCanvas(400, 200, 2, 300, 300, 'cover');
    expect(page.fit).toEqual({ height: 300, scale: 1.5, width: 600, x: -150, y: 0 });
    expect(deliverPointer(page.canvas, 2, page.containerLeft, page.containerTop)).toEqual([100, 0]);
    expect(deliverPointer(page.canvas, 2, page.containerLeft + 300, page.containerTop + 300)).toEqual([300, 200]);
  });

  it('maps the letterbox bars under contain outside the logical area', () => {
    const page = layOutFittedCanvas(400, 200, 2, 300, 300, 'contain');
    expect(page.fit).toEqual({ height: 150, scale: 0.75, width: 300, x: 0, y: 75 });
    const [, y] = deliverPointer(page.canvas, 2, page.containerLeft + 150, page.containerTop + 10);
    expect(y).toBeCloseTo(-65 / 0.75, 9);
  });

  it('changes nothing until called again, and installs no listener', () => {
    const canvas = createBackedCanvas(400, 200, 2);
    const surface = createWebSurfaceFromElement(canvas);
    const addCanvasListener = vi.spyOn(canvas, 'addEventListener');
    const addWindowListener = vi.spyOn(window, 'addEventListener');
    const out = createSurfaceFit();
    fitWebSurfaceCanvas(out, surface, 2, 300, 300, 'contain');
    const before = canvas.style.cssText;
    window.dispatchEvent(new Event('resize'));
    expect(canvas.style.cssText).toBe(before);
    fitWebSurfaceCanvas(out, surface, 2, 600, 300, 'contain');
    expect([canvas.style.width, canvas.style.height, canvas.style.left]).toEqual(['600px', '300px', '0px']);
    expect(addCanvasListener).not.toHaveBeenCalled();
    expect(addWindowListener).not.toHaveBeenCalled();
    addWindowListener.mockRestore();
  });

  it('returns false and writes nothing for a surface that is not a canvas', () => {
    const element = document.createElement('div');
    const out = createSurfaceFit();
    expect(fitWebSurfaceCanvas(out, createWebSurfaceFromElement(element), 2, 300, 300, 'cover')).toBe(false);
    expect(element.style.cssText).toBe('');
    expect(out).toEqual(createSurfaceFit());
  });
});

// A canvas whose backing store is sized for width x height logical units at ratio, rounded up, as a
// canvas view creates it.
function createBackedCanvas(width: number, height: number, ratio: number): HTMLCanvasElement {
  const canvas = document.createElement('canvas');
  canvas.width = Math.ceil(width * ratio);
  canvas.height = Math.ceil(height * ratio);
  return canvas;
}

function deliverPointer(canvas: HTMLCanvasElement, ratio: number, clientX: number, clientY: number): number[] {
  const event = new Event('pointermove') as PointerEvent;
  Object.defineProperties(event, { clientX: { value: clientX }, clientY: { value: clientY } });
  const delivered: number[] = [];
  getWebCoalescedPointerEvents(
    event,
    (data) => delivered.push(data.x, data.y),
    createWebInputIngressSource(canvas, ratio),
  );
  return delivered;
}

// Fits a canvas into a container placed at (23, 41) on the page, then gives the canvas the layout the
// browser would derive from the CSS box the fit wrote (jsdom performs no layout).
function layOutFittedCanvas(
  width: number,
  height: number,
  ratio: number,
  containerWidth: number,
  containerHeight: number,
  mode: SurfaceFitMode,
): {
  canvas: HTMLCanvasElement;
  containerLeft: number;
  containerTop: number;
  fit: ReturnType<typeof createSurfaceFit>;
  left: number;
  top: number;
} {
  const canvas = createBackedCanvas(width, height, ratio);
  const fit = createSurfaceFit();
  fitWebSurfaceCanvas(fit, createWebSurfaceFromElement(canvas), ratio, containerWidth, containerHeight, mode);
  const containerLeft = 23;
  const containerTop = 41;
  const left = containerLeft + parseFloat(canvas.style.left);
  const top = containerTop + parseFloat(canvas.style.top);
  const boxWidth = parseFloat(canvas.style.width);
  const boxHeight = parseFloat(canvas.style.height);
  Object.defineProperties(canvas, {
    clientHeight: { value: boxHeight },
    clientLeft: { value: 0 },
    clientTop: { value: 0 },
    clientWidth: { value: boxWidth },
    offsetHeight: { value: boxHeight },
    offsetWidth: { value: boxWidth },
  });
  canvas.getBoundingClientRect = () => new DOMRect(left, top, boxWidth, boxHeight);
  return { canvas, containerLeft, containerTop, fit, left, top };
}
