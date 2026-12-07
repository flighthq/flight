import type { HostExplanation } from '@flighthq/host/contract';
import type { HostSocketCapabilities } from '@flighthq/socket/contract';

import { webHostSocketGroup } from './webSocketHost.ts';

/** Describes the socket slots the browser host fills and those it leaves absent. */
export function explainWebHostSocketCapabilities(): HostExplanation {
  const group: HostSocketCapabilities = webHostSocketGroup;
  const slots = [
    ['connection', 'HostSocketCapability'],
    ['datagram', 'HostSocketDatagramCapability'],
    ['listener', 'HostSocketListenerCapability'],
    ['resolution', 'HostSocketResolutionCapability'],
    ['tcp', 'HostSocketTcpCapability'],
    ['tls', 'HostSocketTlsCapability'],
  ] as const;
  const capabilities = slots.map(([slot, capability]) => ({
    capability,
    group: 'socket',
    isPresent: group[slot] !== undefined,
    slot,
  }));
  return {
    capabilities,
    groups: [{ group: 'socket', slots: capabilities.filter(({ isPresent }) => isPresent).map(({ slot }) => slot) }],
  };
}
