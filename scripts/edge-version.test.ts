import { describe, expect, it } from 'vitest';

import { getSnapshotChannelForBranch, getSnapshotVersion, parseSnapshotVersion } from './edge-version.ts';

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

describe('parseSnapshotVersion', () => {
  it('reads back the channel, count and sha getSnapshotVersion wrote', () => {
    const input = { base: '0.8.0', baseIsReleased: false, channel: 'next' as const, count: '4211', sha: 'a1b2c3d' };
    expect(parseSnapshotVersion(getSnapshotVersion(input))).toEqual({
      base: '0.8.0',
      channel: 'next',
      count: '4211',
      sha: 'a1b2c3d',
    });
    expect(parseSnapshotVersion('0.8.1-edge.9.0123456789ab')?.channel).toBe('edge');
  });

  it('returns null for a version that is not a snapshot', () => {
    for (const version of [
      '0.8.0',
      '0.8.0-next.12',
      '0.8.0-next.x.a1b2c3d',
      '0.8.0-beta.1.a1b2c3d',
      '0.8.0-next.1.A1B2C3D',
    ]) {
      expect(parseSnapshotVersion(version), version).toBeNull();
    }
  });
});
