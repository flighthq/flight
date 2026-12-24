import type {
  HostSurfaceCapabilities,
  HostSurfaceDisplayCapability,
  HostSurfaceResizeCapability,
} from '@flighthq/surface/contract';

import { webHostSurfaceDisplay, webHostSurfaceResize } from './webHostSurface.ts';

export const webHostSurfaceGroup: {
  display: HostSurfaceDisplayCapability;
  resize: HostSurfaceResizeCapability;
} = {
  display: webHostSurfaceDisplay,
  resize: webHostSurfaceResize,
} satisfies HostSurfaceCapabilities;
