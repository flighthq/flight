import type { HostNetCapabilities, HostNetCapability } from '@flighthq/net/contract';

import { webHostNet } from './webNet.ts';

export const webHostNetGroup: {
  http: HostNetCapability;
} = {
  http: webHostNet,
} satisfies HostNetCapabilities;
