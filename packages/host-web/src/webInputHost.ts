import type { HostInputCapabilities } from '@flighthq/input/contract';

import { webHostInputGamepadRumble, webHostInputIngress } from './webInputIngress.ts';
import {
  webHostInputDropFile,
  webHostInputFocus,
  webHostInputPointerLock,
  webHostInputTarget,
} from './webInputTarget.ts';

export const webHostInput = {
  dropFile: webHostInputDropFile,
  focus: webHostInputFocus,
  gamepadRumble: webHostInputGamepadRumble,
  ingress: webHostInputIngress,
  pointerLock: webHostInputPointerLock,
  target: webHostInputTarget,
} satisfies HostInputCapabilities;
