import type { HostStatusBarCapabilities, HostStatusBarColorCapability } from '@flighthq/statusbar/contract';

import { webHostStatusBarColor } from './webStatusbar.ts';

export const webHostStatusBar: {
  color: HostStatusBarColorCapability;
} = {
  color: webHostStatusBarColor,
} satisfies HostStatusBarCapabilities;
