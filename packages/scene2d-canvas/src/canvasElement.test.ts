import { getSurfaceHandle } from '@flighthq/surface/contract';

import { createCanvasElement } from './canvasElement.ts';
import { canvasTestHost } from './canvasTestSupport.ts';

describe('createCanvasElement', () => {
  it('sets pixel dimensions equal to logical size with default pixelRatio', () => {
    const surface = createCanvasElement(canvasTestHost, 100, 200);
    const canvas = getSurfaceHandle(surface) as HTMLCanvasElement;
    expect(canvas.width).toBe(100);
    expect(canvas.height).toBe(200);
  });

  it('scales pixel dimensions by pixelRatio', () => {
    const surface = createCanvasElement(canvasTestHost, 100, 200, 2);
    const canvas = getSurfaceHandle(surface) as HTMLCanvasElement;
    expect(canvas.width).toBe(200);
    expect(canvas.height).toBe(400);
  });

  it('rounds a fractional backing size up', () => {
    const surface = createCanvasElement(canvasTestHost, 101, 51, 1.5);
    const canvas = getSurfaceHandle(surface) as HTMLCanvasElement;
    expect([canvas.width, canvas.height]).toEqual([152, 77]);
  });

  it('writes no CSS size, leaving the displayed size to the page', () => {
    const surface = createCanvasElement(canvasTestHost, 100, 200, 2);
    const canvas = getSurfaceHandle(surface) as HTMLCanvasElement;
    expect(canvas.style.cssText).toBe('');
  });
});
