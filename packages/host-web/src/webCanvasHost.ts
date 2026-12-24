import type { HostCanvasCapabilities, HostCanvasCapability } from '@flighthq/surface/contract';

import { webHostCanvas } from './webHostCanvas.ts';

export const webHostCanvasGroup: {
  context: HostCanvasCapability;
} = {
  context: webHostCanvas,
} satisfies HostCanvasCapabilities;
