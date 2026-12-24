import type {
  HostPowerCapabilities,
  HostPowerChangeCapability,
  HostPowerKeepAwakeCapability,
  HostPowerStatusCapability,
  HostPowerSuspensionCapability,
} from '@flighthq/power/contract';

import { webHostPowerChange, webHostPowerKeepAwake, webHostPowerStatus, webHostPowerSuspension } from './webPower.ts';

export const webHostPower: {
  change: HostPowerChangeCapability;
  keepAwake: Readonly<HostPowerKeepAwakeCapability>;
  status: HostPowerStatusCapability;
  suspension: Readonly<HostPowerSuspensionCapability>;
} = {
  change: webHostPowerChange,
  keepAwake: webHostPowerKeepAwake,
  status: webHostPowerStatus,
  suspension: webHostPowerSuspension,
} satisfies HostPowerCapabilities;
