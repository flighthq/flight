import type { RasterScaleMode } from '@flighthq/scene2d/contract';
import { explainCanvasTextRaster, setCanvasTextRaster } from '@flighthq/surface/contract';
import type { CanvasTextRaster, CanvasTextRasterExplanation } from '@flighthq/surface/contract';

import { getCanvasActiveRenderPass } from './canvasRenderPass.ts';
import { getCanvasRenderStateRuntime } from './canvasRenderState.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

// A text node's glyph raster on the canvas renderer. The renderer fills text as vectors straight onto
// its target, so the canvas host rasterizes the glyphs and no bitmap of the text is ever sampled or
// stretched.

// Asks the canvas host to fill the active target's later text with raster. A browser canvas host has no
// seam for it, so this does nothing there.
export function applyCanvasTextRaster(state: CanvasRenderState, raster: Readonly<CanvasTextRaster>): void {
  const pass = getCanvasActiveRenderPass(state);
  const host = getCanvasRenderStateRuntime(state).canvasHost;
  if (pass === null || host === undefined) return;
  setCanvasTextRaster(host, pass.target.surface, raster);
}

// Explains which of a text node's raster controls the canvas renderer leaves unapplied. Glyph
// antialiasing, hinting and positioning are the canvas host's to apply (see explainCanvasTextRaster); a
// browser canvas applies none. A fixed or screen raster scale is always unapplied here: text is filled at the
// target's own resolution, never rasterized once and stretched, and it is reported as 'rasterScale'
// rather than approximated. Smoothing samples a rasterized bitmap, which this renderer does not make,
// so it is never listed.
export function explainCanvasScene2DTextRaster(
  out: CanvasTextRasterExplanation,
  state: CanvasRenderState,
  raster: Readonly<CanvasTextRaster>,
  rasterScaleMode: RasterScaleMode,
): void {
  const host = getCanvasRenderStateRuntime(state).canvasHost;
  if (host !== undefined) {
    explainCanvasTextRaster(out, host, raster);
  } else {
    out.reason = 'platform-rasterizes-text';
    out.unsupported.length = 0;
    out.unsupported.push('antialiasing', 'fractionalPositioning', 'hinting');
  }
  if (rasterScaleMode !== 'display') out.unsupported.push('rasterScale');
}
