import type { TextRasterScaleMode } from './types.ts';

// The device pixels per unit a text node rasterizes at: the display's displayPixelRatio under 'display',
// or the node's rasterScale under 'fixed'. A fixed scale that is not a finite positive number falls back
// to the display ratio, as an unset one would.
export function computeTextRasterPixelRatio(
  mode: TextRasterScaleMode,
  rasterScale: number,
  displayPixelRatio: number,
): number {
  if (mode === 'fixed' && Number.isFinite(rasterScale) && rasterScale > 0) return rasterScale;
  return displayPixelRatio;
}
