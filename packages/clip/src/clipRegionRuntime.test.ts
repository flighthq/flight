import { describe, expect, it } from 'vitest';

import {
  acquireClipRegionFromPool,
  clipRegionStateStateStore,
  createClipRegionState,
  isClipRegionReleased,
  releaseClipRegionToPool,
} from './clipRegionRuntime.ts';
import { acquireClipRegion } from './contract.ts';

describe('acquireClipRegionFromPool', () => {
  it('removes the most recently pooled region', () => {
    const clip = acquireClipRegion();
    releaseClipRegionToPool(clip);
    expect(acquireClipRegionFromPool()).toBe(clip);
  });
});

describe('createClipRegionState', () => {
  it('stores an aggregate privately', () => {
    const created = createClipRegionState();
    expect(clipRegionStateStateStore.has(created)).toBe(true);
    expect(Object.keys(created)).toEqual([]);
  });
});

describe('isClipRegionReleased', () => {
  it('checks membership in the logical pool', () => {
    const clip = acquireClipRegion();
    expect(isClipRegionReleased(clip)).toBe(false);
    releaseClipRegionToPool(clip);
    expect(isClipRegionReleased(clip)).toBe(true);
    expect(acquireClipRegionFromPool()).toBe(clip);
  });
});

describe('releaseClipRegionToPool', () => {
  it('adds a region to the logical pool', () => {
    const clip = acquireClipRegion();
    releaseClipRegionToPool(clip);
    expect(isClipRegionReleased(clip)).toBe(true);
    expect(acquireClipRegionFromPool()).toBe(clip);
  });
});
