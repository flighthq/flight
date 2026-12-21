import type { CanvasSurface, HostCanvasCapability } from '@flighthq/surface/contract';

// Creates an offscreen CanvasSurface for presentation, its backing store sized in device pixels:
// ceil(width * pixelRatio) x ceil(height * pixelRatio). It writes no CSS: the page decides the displayed
// size, through setSurfaceDisplaySize, a fit helper, or its own stylesheet. The caller attaches the element
// to the DOM via `getSurfaceHandle(surface)`. createCanvasView builds the matching state and target too.
export function createCanvasElement(
  canvasHost: Readonly<HostCanvasCapability>,
  width: number,
  height: number,
  pixelRatio: number = 1,
): CanvasSurface {
  const surface = canvasHost.createSurface(Math.ceil(width * pixelRatio), Math.ceil(height * pixelRatio));
  if (surface === null) throw new Error('Failed to create Canvas element.');
  return surface;
}
