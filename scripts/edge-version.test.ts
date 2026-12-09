import { describe, expect, it } from 'vitest';

import { getSnapshotChannelForBranch, getSnapshotVersion } from './edge-version.ts';

describe('getSnapshotChannelForBranch', () => {
  it('maps the release branches to their channels', () => {
    expect(getSnapshotChannelForBranch('develop')).toBe('edge');
    expect(getSnapshotChannelForBranch('main')).toBe('next');
  });

  it('rejects any other branch', () => {
    expect(getSnapshotChannelForBranch('staging')).toBeUndefined();
  });
});

describe('getSnapshotVersion', () => {
  it('uses the manifest version as written when it is not yet released', () => {
    expect(
      getSnapshotVersion({ base: '0.8.0', baseIsReleased: false, channel: 'edge', count: '12905', sha: 'abc1234' }),
    ).toBe('0.8.0-edge.12905.abc1234');
  });

  it('uses the next patch as a placeholder when the manifest version is already released', () => {
    expect(
      getSnapshotVersion({ base: '0.7.0', baseIsReleased: true, channel: 'next', count: '12906', sha: 'abc1234' }),
    ).toBe('0.7.1-next.12906.abc1234');
  });
});
