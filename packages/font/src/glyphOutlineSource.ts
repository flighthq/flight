import { rasterizeGlyphOutlineSource, resolveGlyphOutlineScale } from './glyphOutlineRaster.ts';
import type {
  GlyphMetrics,
  GlyphOutlineSource,
  GlyphRasterizedBitmap,
  HostGlyphRasterizerCapability,
} from './types.ts';

export function allocateGlyphRasterizerBackendFromGlyphOutlineSource(
  source: GlyphOutlineSource,
): HostGlyphRasterizerCapability {
  const out = {} as HostGlyphRasterizerCapability;
  initializeGlyphRasterizerBackendFromGlyphOutlineSource(out, source);
  return out;
}

// Adapts an index-keyed vector font into the codepoint-keyed rasterizer consumed by glyphatlas. The
// adapter is bound to one source, so callers can install it on one GlyphAtlas through
// `GlyphAtlasOptions.rasterizerBackend` without changing the process-wide backend. Rasterization is a
// portable 4x4 coverage scan over flattened contours: it needs no DOM/canvas and therefore works for
// imported fonts in browser, worker, native-host, and headless environments alike. It does not hint:
// GlyphRasterizeOptions.hinting is left unapplied, as by a host rasterizer that cannot hint, so the
// grid fitter stays out of the bundle. initializeHintedGlyphRasterizerBackendFromGlyphOutlineSource
// applies it.
export function initializeGlyphRasterizerBackendFromGlyphOutlineSource(
  out: HostGlyphRasterizerCapability,
  source: GlyphOutlineSource,
): void {
  out.measureMetrics = (options): GlyphMetrics | null => {
    const metrics = source.getGlyphOutlineMetrics();
    const scale = resolveGlyphOutlineScale(metrics.unitsPerEm, options.fontSize);
    if (scale === null) return null;
    return {
      ascent: metrics.ascent * scale,
      descent: metrics.descent * scale,
      lineGap: metrics.lineGap * scale,
    };
  };
  out.rasterize = (codePoint, options): GlyphRasterizedBitmap | null => {
    return rasterizeGlyphOutlineSource(source, codePoint, options, null);
  };
}
