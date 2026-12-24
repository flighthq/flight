import type { HostHapticsCapabilities, HostHapticsCapability } from '@flighthq/haptics/contract';

import { webHostHaptics } from './webHaptics.ts';

export const webHostHapticsGroup: {
  engine: HostHapticsCapability;
} = {
  engine: webHostHaptics,
} satisfies HostHapticsCapabilities;
