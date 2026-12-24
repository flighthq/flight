import type {
  HostMediaSessionActionCapability,
  HostMediaSessionCapabilities,
  HostMediaSessionCapability,
} from '@flighthq/mediasession/contract';

import { webHostMediaSession, webHostMediaSessionAction } from './webMediasession.ts';

export const webHostMediaSessionGroup: {
  action: HostMediaSessionActionCapability;
  control: HostMediaSessionCapability;
} = {
  action: webHostMediaSessionAction,
  control: webHostMediaSession,
} satisfies HostMediaSessionCapabilities;
