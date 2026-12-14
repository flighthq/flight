import type { CanvasTextRaster, CanvasTextRasterExplanation, HostCanvasCapability, Surface } from './types.ts';

// The default text raster: greyscale antialiasing, light hinting and fractional positioning.
export function createCanvasTextRaster(): CanvasTextRaster {
  return { antialiasing: 'greyscale', fractionalPositioning: true, hinting: 'light' };
}

// An explanation record to fill with explainCanvasTextRaster.
export function createCanvasTextRasterExplanation(): CanvasTextRasterExplanation {
  return { reason: 'applied', unsupported: [] };
}

// Explains whether hostCanvas rasterizes text as raster asks. A host without a text raster seam
// rasterizes by the platform's rules, so every setting is unsupported there: the request is reported,
// not mapped to the nearest platform option.
export function explainCanvasTextRaster(
  out: CanvasTextRasterExplanation,
  hostCanvas: Readonly<HostCanvasCapability>,
  _raster: Readonly<CanvasTextRaster>,
): void {
  out.unsupported.length = 0;
  if (hostCanvas.setTextRaster !== undefined) {
    out.reason = 'applied';
    return;
  }
  out.reason = 'platform-rasterizes-text';
  out.unsupported.push('antialiasing', 'fractionalPositioning', 'hinting');
}

// Sets how the context of surface rasterizes glyphs in its later fillText calls. Returns false when the
// host rasterizes text by the platform's rules or did not create surface; the context then draws as
// before. explainCanvasTextRaster says which settings such a host leaves unapplied.
export function setCanvasTextRaster(
  hostCanvas: Readonly<HostCanvasCapability>,
  surface: Readonly<Surface>,
  raster: Readonly<CanvasTextRaster>,
): boolean {
  return hostCanvas.setTextRaster?.(surface, raster) ?? false;
}
