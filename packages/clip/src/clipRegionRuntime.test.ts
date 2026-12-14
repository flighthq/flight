import { describe, expect, it } from 'vitest';

import {
  acquireClipRegionFromPool,
  clipRegionStateStateStore,
  createClipRegionState,
  getClipRegionContoursGuard,
  getClipRegionReleaseGuard,
  getClipRegionUseGuard,
  isClipRegionReleased,
  releaseClipRegionToPool,
  setClipRegionContoursGuardSlot,
  setClipRegionReleaseGuardSlot,
  setClipRegionUseGuardSlot,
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

describe('getClipRegionContoursGuard', () => {
  it('reads the current contour guard', () => {
    const guard = () => undefined;
    setClipRegionContoursGuardSlot(guard);
    expect(getClipRegionContoursGuard()).toBe(guard);
    setClipRegionContoursGuardSlot(null);
  });
});

describe('getClipRegionReleaseGuard', () => {
  it('reads the current release guard', () => {
    const guard = () => undefined;
    setClipRegionReleaseGuardSlot(guard);
    expect(getClipRegionReleaseGuard()).toBe(guard);
    setClipRegionReleaseGuardSlot(null);
  });
});

describe('getClipRegionUseGuard', () => {
  it('reads the current use guard', () => {
    const guard = () => undefined;
    setClipRegionUseGuardSlot(guard);
    expect(getClipRegionUseGuard()).toBe(guard);
    setClipRegionUseGuardSlot(null);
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

describe('setClipRegionContoursGuardSlot', () => {
  it('replaces and clears the contour guard', () => {
    const guard = () => undefined;
    setClipRegionContoursGuardSlot(guard);
    expect(getClipRegionContoursGuard()).toBe(guard);
    setClipRegionContoursGuardSlot(null);
    expect(getClipRegionContoursGuard()).toBeNull();
  });
});

describe('setClipRegionReleaseGuardSlot', () => {
  it('replaces and clears the release guard', () => {
    const guard = () => undefined;
    setClipRegionReleaseGuardSlot(guard);
    expect(getClipRegionReleaseGuard()).toBe(guard);
    setClipRegionReleaseGuardSlot(null);
    expect(getClipRegionReleaseGuard()).toBeNull();
  });
});

describe('setClipRegionUseGuardSlot', () => {
  it('replaces and clears the use guard', () => {
    const guard = () => undefined;
    setClipRegionUseGuardSlot(guard);
    expect(getClipRegionUseGuard()).toBe(guard);
    setClipRegionUseGuardSlot(null);
    expect(getClipRegionUseGuard()).toBeNull();
  });
});
