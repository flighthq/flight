import type { HostVideoCapabilities, HostVideoCapability } from '@flighthq/video/contract';

import { webHostVideo } from './webVideoCapability.ts';

export const webHostVideoGroup: {
  playback: HostVideoCapability;
} = {
  playback: webHostVideo,
} satisfies HostVideoCapabilities;
