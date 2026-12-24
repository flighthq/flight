import type { HostGeolocationCapability } from '@flighthq/geolocation/contract';
import type { HostGeolocationCapabilities } from '@flighthq/host/contract';

import { webHostGeolocation } from './webGeolocation.ts';

export const webHostGeolocationGroup: {
  position: HostGeolocationCapability;
} = {
  position: webHostGeolocation,
} satisfies HostGeolocationCapabilities;
