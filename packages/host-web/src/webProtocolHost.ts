import type { HostProtocolCapabilities } from '@flighthq/host/contract';
import type { HostProtocolLaunchCapability, HostProtocolRegistrationCapability } from '@flighthq/protocol/contract';

import { webHostProtocolLaunch, webHostProtocolRegistration } from './webProtocol.ts';

export const webHostProtocol: {
  launch: HostProtocolLaunchCapability;
  registration: HostProtocolRegistrationCapability;
} = {
  launch: webHostProtocolLaunch,
  registration: webHostProtocolRegistration,
} satisfies HostProtocolCapabilities;
