import { describe, expect, it } from 'vitest';

import { explainWebHostSocketCapabilities } from './webSocketExplanation.ts';

describe('explainWebHostSocketCapabilities', () => {
  it('reports WebSocket and the absent native socket capabilities by name', () => {
    const explanation = explainWebHostSocketCapabilities();
    expect(explanation.groups).toEqual([{ group: 'socket', slots: ['connection'] }]);
    expect(explanation.capabilities.map(({ slot, isPresent }) => [slot, isPresent])).toEqual([
      ['connection', true],
      ['datagram', false],
      ['listener', false],
      ['resolution', false],
      ['tcp', false],
      ['tls', false],
    ]);
  });
});
