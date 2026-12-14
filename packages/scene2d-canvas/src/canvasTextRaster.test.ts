import { createCanvasTextRaster, createCanvasTextRasterExplanation } from '@flighthq/surface/contract';
import type { CanvasTextRaster, HostCanvasCapability, Surface } from '@flighthq/surface/contract';
import { describe, expect, it } from 'vitest';

import { createCanvasRenderState } from './canvasRenderState.ts';
import { applyCanvasTextRaster, explainCanvasScene2DTextRaster } from './canvasTextRaster.ts';

function createTestCanvasHost(setTextRaster?: HostCanvasCapability['setTextRaster']): HostCanvasCapability {
  return {
    acquire: () => null,
    create: () => null,
    createSurface: () => null,
    destroySurface: () => {},
    release: () => {},
    ...(setTextRaster !== undefined ? { setTextRaster } : {}),
  };
}

describe('applyCanvasTextRaster', () => {
  it('does nothing outside a pass', () => {
    let calls = 0;
    const state = createCanvasRenderState({
      canvasHost: createTestCanvasHost(() => {
        calls++;
        return true;
      }),
    });
    applyCanvasTextRaster(state, createCanvasTextRaster());
    expect(calls).toBe(0);
  });
});

describe('explainCanvasScene2DTextRaster', () => {
  it('leaves only a fixed raster scale unapplied on a host with a text raster seam', () => {
    const state = createCanvasRenderState({
      canvasHost: createTestCanvasHost((_surface: Readonly<Surface>, _raster: Readonly<CanvasTextRaster>) => true),
    });
    const out = createCanvasTextRasterExplanation();
    explainCanvasScene2DTextRaster(out, state, createCanvasTextRaster(), 'display');
    expect(out).toEqual({ reason: 'applied', unsupported: [] });
    explainCanvasScene2DTextRaster(out, state, createCanvasTextRaster(), 'fixed');
    expect(out.unsupported).toEqual(['rasterScale']);
  });

  it('names every glyph setting on a browser canvas host', () => {
    const state = createCanvasRenderState({ canvasHost: createTestCanvasHost() });
    const out = createCanvasTextRasterExplanation();
    explainCanvasScene2DTextRaster(out, state, createCanvasTextRaster(), 'fixed');
    expect(out).toEqual({
      reason: 'platform-rasterizes-text',
      unsupported: ['antialiasing', 'fractionalPositioning', 'hinting', 'rasterScale'],
    });
  });
});
