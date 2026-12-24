import type { HostDeviceCapabilities, HostDeviceCapability } from '@flighthq/device/contract';

import { webHostDevice } from './webDevice.ts';

export const webHostDeviceGroup: {
  info: HostDeviceCapability;
} = {
  info: webHostDevice,
} satisfies HostDeviceCapabilities;
