import type { HostSoftKeyboardCapabilities } from '@flighthq/host/contract';
import type {
  HostSoftKeyboardChangeCapability,
  HostSoftKeyboardInfoCapability,
  HostSoftKeyboardVisibilityCapability,
} from '@flighthq/keyboard/contract';

import { webHostSoftKeyboardChange, webHostSoftKeyboardInfo, webHostSoftKeyboardVisibility } from './webKeyboard.ts';

export const webHostSoftKeyboard: {
  change: HostSoftKeyboardChangeCapability;
  info: HostSoftKeyboardInfoCapability;
  visibility: HostSoftKeyboardVisibilityCapability;
} = {
  change: webHostSoftKeyboardChange,
  info: webHostSoftKeyboardInfo,
  visibility: webHostSoftKeyboardVisibility,
} satisfies HostSoftKeyboardCapabilities;
