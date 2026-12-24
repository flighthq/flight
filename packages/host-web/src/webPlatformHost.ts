import type { HostPlatformCapabilities, HostPlatformCapability } from '@flighthq/platform/contract';

import { webHostPlatform } from './webPlatform.ts';

export const webHostPlatformGroup: {
  info: HostPlatformCapability;
} = {
  info: webHostPlatform,
} satisfies HostPlatformCapabilities;
