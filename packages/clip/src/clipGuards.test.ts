// Generated from crates/flight-clip/tests/clip_guards_test.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { createRectangle } from '@flighthq/geometry/contract';
import { createLogState, createMemoryLogSink, getMemoryLogSinkEntries, setLogSink } from '@flighthq/log/contract';
import { describe, expect, it } from 'vitest';

import {
  acquireClipRegion,
  clipRegionContainsPoint,
  createClipGuards,
  createClipRegionFromContours,
  createClipRegionFromRectangle,
  createGuardedClipRegionFromContours,
  equalsClipRegion,
  explainClipRegion,
  initializeClipGuards,
  releaseGuardedClipRegion,
  setClipRegionToContours,
  setGuardedClipRegionToContours,
} from './contract.ts';

function triangle(): number[][] {
  return [[0.0, 0.0, 10.0, 0.0, 0.0, 10.0]];
}

describe('createClipGuards', () => {
  it('retains the log state and clock without sampling it', () => {
    const logs = createLogState();
    const clock = (): number => {
      throw new Error('the clock is sampled only when a misuse is reported');
    };
    const guards = createClipGuards(logs, clock);
    expect(guards.logState).toBe(logs);
    expect(guards.clock).toBe(clock);
  });
});

describe('createGuardedClipRegionFromContours', () => {
  it('warns once per invalid reason and creates the same region', () => {
    const logs = createLogState();
    const sink = createMemoryLogSink(16);
    setLogSink(logs, sink.sink);
    const guards = createClipGuards(logs, () => 10.0);
    const invalid = [[0.0, 0.0, 1.0]];
    const region = createGuardedClipRegionFromContours(guards, invalid, 'nonZero');
    createGuardedClipRegionFromContours(guards, invalid, 'nonZero');
    createGuardedClipRegionFromContours(guards, triangle(), 'nonZero');
    let entries = [] as never[];
    getMemoryLogSinkEntries(entries, sink);
    expect(entries.length).toEqual(1);
    const plain = createClipRegionFromContours(invalid, 'nonZero');
    expect(equalsClipRegion(region, plain)).toBe(true);
  });
});

describe('initializeClipGuards', () => {
  it('rebinds the log state and clock', () => {
    const first = createLogState();
    const second = createLogState();
    const guards = createClipGuards(first, () => 1.0);
    initializeClipGuards(guards, second, () => 2.0);
    expect(guards.logState).toBe(second);
    expect(guards.clock()).toEqual(2.0);
  });
});

describe('releaseGuardedClipRegion', () => {
  it('empties the region on the first release and reports it released', () => {
    const logs = createLogState();
    const sink = createMemoryLogSink(16);
    setLogSink(logs, sink.sink);
    const guards = createClipGuards(logs, () => 10.0);
    const region = acquireClipRegion();
    setClipRegionToContours(region, triangle(), 'evenOdd');
    const version = region.version;
    releaseGuardedClipRegion(guards, region);
    expect(region.rect).toEqual(createRectangle(0.0, 0.0, 0.0, 0.0));
    expect(region.contours).toEqual(null);
    expect(region.winding).toEqual('nonZero');
    expect(region.version).toEqual((version + 1) >>> 0);
    expect(clipRegionContainsPoint(region, 1.0, 1.0)).toBe(false);
    expect(explainClipRegion(region).status).toEqual('released');
    let entries = [] as never[];
    getMemoryLogSinkEntries(entries, sink);
    expect(entries.length === 0).toBe(true);
    expect(acquireClipRegion() === region).toBe(true);
  });

  it('warns and refuses a duplicate release without touching the region', () => {
    const logs = createLogState();
    const sink = createMemoryLogSink(16);
    setLogSink(logs, sink.sink);
    const guards = createClipGuards(logs, () => 10.0);
    const region = acquireClipRegion();
    releaseGuardedClipRegion(guards, region);
    const version = region.version;
    releaseGuardedClipRegion(guards, region);
    releaseGuardedClipRegion(guards, region);
    expect(region.version).toEqual(version);
    let entries = [] as never[];
    getMemoryLogSinkEntries(entries, sink);
    expect(entries.length).toEqual(1);
    const first = acquireClipRegion();
    const second = acquireClipRegion();
    expect(first === region).toBe(true);
    expect(second === region).toBe(false);
  });

  it('resets the region when it is acquired again', () => {
    const logs = createLogState();
    const guards = createClipGuards(logs, () => 10.0);
    const region = acquireClipRegion();
    setClipRegionToContours(region, triangle(), 'evenOdd');
    releaseGuardedClipRegion(guards, region);
    const reacquired = acquireClipRegion();
    expect(reacquired === region).toBe(true);
    expect(reacquired.rect).toEqual(createRectangle(0.0, 0.0, 0.0, 0.0));
    expect(reacquired.contours).toEqual(null);
    expect(reacquired.version).toEqual(0);
    expect(explainClipRegion(region).status).toEqual('active');
  });
});

describe('setGuardedClipRegionToContours', () => {
  it('warns on invalid contours and sets the region', () => {
    const logs = createLogState();
    const sink = createMemoryLogSink(16);
    setLogSink(logs, sink.sink);
    const guards = createClipGuards(logs, () => 10.0);
    const region = createClipRegionFromRectangle(createRectangle(0.0, 0.0, 1.0, 1.0));
    setGuardedClipRegionToContours(guards, region, triangle(), 'evenOdd');
    setGuardedClipRegionToContours(guards, region, [[0.0, 0.0, 1.0, 1.0]], 'nonZero');
    let entries = [] as never[];
    getMemoryLogSinkEntries(entries, sink);
    expect(entries.length).toEqual(1);
    expect(region.version).toEqual(2);
  });
});
