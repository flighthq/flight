import { describe, expect, it } from 'vitest';

import {
  createCanvasTextRaster,
  createCanvasTextRasterExplanation,
  explainCanvasTextRaster,
  setCanvasTextRaster,
} from './canvasTextRaster.ts';
import { allocateSurface } from './surface.ts';
import type { CanvasSurface, CanvasTextRaster, HostCanvasCapability, Surface } from './types.ts';

function createTestCanvasCapability(): HostCanvasCapability {
  return {
    acquire: () => null,
    create: () => null,
    createSurface: () => null,
    destroySurface: () => {},
    release: () => {},
  };
}

const surface: Surface = allocateSurface<CanvasSurface>(null);

describe('createCanvasTextRaster', () => {
  it('defaults to greyscale, light hinting and fractional positioning', () => {
    expect(createCanvasTextRaster()).toEqual({
      antialiasing: 'greyscale',
      fractionalPositioning: true,
      hinting: 'light',
    });
  });
});

describe('createCanvasTextRasterExplanation', () => {
  it('starts applied with nothing unsupported', () => {
    expect(createCanvasTextRasterExplanation()).toEqual({ reason: 'applied', unsupported: [] });
  });
});

describe('explainCanvasTextRaster', () => {
  it('names every setting a platform-rasterized canvas leaves unapplied', () => {
    const explanation = createCanvasTextRasterExplanation();
    explanation.unsupported.push('stale');
    explainCanvasTextRaster(explanation, createTestCanvasCapability(), createCanvasTextRaster());
    expect(explanation).toEqual({
      reason: 'platform-rasterizes-text',
      unsupported: ['antialiasing', 'fractionalPositioning', 'hinting'],
    });
  });

  it('reports a canvas with a text raster seam as applied', () => {
    const explanation = createCanvasTextRasterExplanation();
    explanation.unsupported.push('stale');
    const hostCanvas = { ...createTestCanvasCapability(), setTextRaster: () => true };
    explainCanvasTextRaster(explanation, hostCanvas, createCanvasTextRaster());
    expect(explanation).toEqual({ reason: 'applied', unsupported: [] });
  });
});

describe('setCanvasTextRaster', () => {
  it('forwards the surface and raster to the host seam', () => {
    let seen: Readonly<CanvasTextRaster> | null = null;
    let seenSurface: Readonly<Surface> | null = null;
    const hostCanvas: HostCanvasCapability = {
      ...createTestCanvasCapability(),
      setTextRaster: (nextSurface, raster) => {
        seenSurface = nextSurface;
        seen = raster;
        return true;
      },
    };
    const raster: CanvasTextRaster = { antialiasing: 'none', fractionalPositioning: false, hinting: 'full' };
    expect(setCanvasTextRaster(hostCanvas, surface, raster)).toBe(true);
    expect(seen).toBe(raster);
    expect(seenSurface).toBe(surface);
  });

  it('returns false on a host whose platform rasterizes text', () => {
    expect(setCanvasTextRaster(createTestCanvasCapability(), surface, createCanvasTextRaster())).toBe(false);
  });
});
