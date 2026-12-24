import type { HostLifecycleCapabilities, HostLifecycleCapability } from '@flighthq/lifecycle/contract';

import { webHostLifecycle } from './webLifecycle.ts';

export const webHostLifecycleGroup: {
  state: HostLifecycleCapability;
} = {
  state: webHostLifecycle,
} satisfies HostLifecycleCapabilities;
