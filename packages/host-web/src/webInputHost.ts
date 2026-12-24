import type {
  HostInputCapabilities,
  HostInputDropFileCapability,
  HostInputFocusCapability,
  HostInputGamepadRumbleCapability,
  HostInputIngressCapability,
  HostInputPointerLockCapability,
  HostInputTargetCapability,
} from '@flighthq/input/contract';

import { webHostInputGamepadRumble, webHostInputIngress } from './webInputIngress.ts';
import {
  webHostInputDropFile,
  webHostInputFocus,
  webHostInputPointerLock,
  webHostInputTarget,
} from './webInputTarget.ts';

export const webHostInput: {
  dropFile: HostInputDropFileCapability;
  focus: HostInputFocusCapability;
  gamepadRumble: HostInputGamepadRumbleCapability;
  ingress: HostInputIngressCapability;
  pointerLock: HostInputPointerLockCapability;
  target: HostInputTargetCapability;
} = {
  dropFile: webHostInputDropFile,
  focus: webHostInputFocus,
  gamepadRumble: webHostInputGamepadRumble,
  ingress: webHostInputIngress,
  pointerLock: webHostInputPointerLock,
  target: webHostInputTarget,
} satisfies HostInputCapabilities;
