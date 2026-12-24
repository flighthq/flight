import type { HostImageCapabilities } from '@flighthq/host/contract';
import type { HostImageCapability } from '@flighthq/image/contract';

import { webHostImage } from './webImage.ts';

export const webHostImageGroup: {
  loader: HostImageCapability;
} = {
  loader: webHostImage,
} satisfies HostImageCapabilities;
