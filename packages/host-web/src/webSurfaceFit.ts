import { computeSurfaceFit } from '@flighthq/surface/contract';
import type { Surface, SurfaceFit, SurfaceFitMode } from '@flighthq/surface/contract';

import { getWebSurfaceCanvasHandle } from './webSurfaceHandle.ts';

/**
 * Fits a canvas surface into a container of containerWidth x containerHeight CSS pixels and places it
 * there, writing the result into out (see computeSurfaceFit). The fitted content is the canvas backing
 * store in logical units, its pixel size divided by pixelRatio, so one logical unit is exactly
 * out.scale CSS pixels.
 *
 * The canvas is positioned absolutely at (out.x, out.y) with an explicit CSS width and height: its
 * container must be a positioned element, and under 'cover' should clip its overflow. Nothing listens
 * for resizes: call it again when the container changes. Pointer positions from
 * createWebInputIngressSource(canvas, pixelRatio) stay in logical units under any fit, because ingress
 * reads the box this writes. Returns false, writing nothing, when the surface is not a canvas.
 */
export function fitWebSurfaceCanvas(
  out: SurfaceFit,
  surface: Readonly<Surface>,
  pixelRatio: number,
  containerWidth: number,
  containerHeight: number,
  mode: SurfaceFitMode,
): boolean {
  const canvas = getWebSurfaceCanvasHandle(surface);
  if (canvas === null) return false;
  const ratio = pixelRatio > 0 && Number.isFinite(pixelRatio) ? pixelRatio : 1;
  computeSurfaceFit(out, canvas.width / ratio, canvas.height / ratio, containerWidth, containerHeight, mode);
  const style = canvas.style;
  style.position = 'absolute';
  style.left = `${out.x}px`;
  style.top = `${out.y}px`;
  style.width = `${out.width}px`;
  style.height = `${out.height}px`;
  return true;
}
