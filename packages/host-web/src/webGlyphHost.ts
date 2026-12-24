import type { HostGlyphRasterizerCapability } from '@flighthq/font/contract';
import type { HostGlyphCapabilities } from '@flighthq/host/contract';

import { webHostGlyphRasterizer } from './webGlyphRasterizer.ts';

export const webHostGlyph: {
  rasterizer: HostGlyphRasterizerCapability;
} = {
  rasterizer: webHostGlyphRasterizer,
} satisfies HostGlyphCapabilities;
