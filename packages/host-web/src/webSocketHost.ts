import type { HostSocketCapabilities, HostSocketCapability } from '@flighthq/socket/contract';

import { webHostSocket } from './webSocket.ts';

export const webHostSocketGroup: {
  connection: HostSocketCapability;
} = {
  connection: webHostSocket,
} satisfies HostSocketCapabilities;
