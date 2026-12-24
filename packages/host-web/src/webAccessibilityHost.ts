import type { HostAccessibilityCapability } from '@flighthq/accessibility/contract';
import type { HostAccessibilityCapabilities } from '@flighthq/host/contract';

import { webHostAccessibility } from './webAccessibility.ts';

export const webHostAccessibilityGroup: {
  tree: HostAccessibilityCapability;
} = {
  tree: webHostAccessibility,
} satisfies HostAccessibilityCapabilities;
