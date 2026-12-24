import type { HostSensorsCapabilities, HostSensorsCapability } from '@flighthq/sensors/contract';

import { webHostSensors } from './webSensors.ts';

export const webHostSensorsGroup: {
  query: HostSensorsCapability;
} = {
  query: webHostSensors,
} satisfies HostSensorsCapabilities;
