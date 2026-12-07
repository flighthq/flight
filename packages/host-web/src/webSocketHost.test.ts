import type { HostSocketCapabilities } from '@flighthq/socket/contract';

import { webHostSocket } from './webSocket.ts';
import { webHostSocketGroup } from './webSocketHost.ts';

describe('webHostSocketGroup', () => {
  it('publishes the socket leaf under the group slot that scopes it', () => {
    const group: HostSocketCapabilities = webHostSocketGroup;

    expect(group).toBe(webHostSocketGroup);
    expect(webHostSocketGroup).not.toBe(webHostSocket);
    expect(webHostSocketGroup.connection).toBe(webHostSocket);
    expect(Object.keys(webHostSocketGroup)).toEqual(['connection']);
    expect(group.datagram).toBeUndefined();
    expect(group.listener).toBeUndefined();
    expect(group.resolution).toBeUndefined();
    expect(group.tcp).toBeUndefined();
    expect(group.tls).toBeUndefined();
  });

  it('exports only the direct group value', async () => {
    const source = await import('./webSocketHost.ts');
    expect(Object.keys(source)).toEqual(['webHostSocketGroup']);
  });
});
