import type { HostFontLoadingCapability } from '@flighthq/font/contract';
import type { HostFontCapabilities } from '@flighthq/host/contract';

import { webHostFontLoading } from './webFontLoading.ts';

export const webHostFont: {
  loader: HostFontLoadingCapability;
} = {
  loader: webHostFontLoading,
} satisfies HostFontCapabilities;
