import type { Entity } from '@flighthq/entity/contract';
import type { Matrix } from '@flighthq/geometry/contract';
import type { CanvasSurface } from '@flighthq/surface/contract';

import type { CanvasRenderState } from './CanvasRenderState.ts';
import type { CanvasScreenRenderTarget } from './CanvasRenderTarget.ts';

/**
 * One canvas drawn at a logical size and pixel ratio stated once, at createCanvasView.
 *
 * - Logical size (width x height): the units the scene is authored in and pointer positions arrive in.
 * - Pixel ratio: backing-store pixels per logical unit. The backing store is ceil(width * pixelRatio) x
 *   ceil(height * pixelRatio) pixels; the rounded-up fraction of a pixel at the right and bottom edges
 *   is never drawn.
 * - renderTransform: scale(pixelRatio), logical units to backing pixels. Pass it to
 *   renderCanvasScene2D(pass, root, view.renderTransform); the scene root stays unscaled.
 * - CSS display size: never written by the view. Set it with setSurfaceDisplaySize or fit it to a
 *   container with the web host's fitWebSurfaceCanvas; any display size keeps pointers in logical units
 *   when the input source is created with the same pixelRatio.
 *
 * Fields change only through resizeCanvasView.
 */
export interface CanvasView extends Entity {
  height: number;
  pixelRatio: number;
  readonly renderTransform: Matrix;
  readonly screen: CanvasScreenRenderTarget;
  readonly state: CanvasRenderState;
  readonly surface: CanvasSurface;
  width: number;
}
