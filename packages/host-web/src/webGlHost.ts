import type { HostGlCapabilities, HostGlCapability } from '@flighthq/render-gl/contract';

import { webHostGl } from './webHostGl.ts';

export const webHostGlGroup: {
  context: HostGlCapability;
} = {
  context: webHostGl,
} satisfies HostGlCapabilities;
