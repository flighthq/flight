import { createRectangle } from '@flighthq/geometry/contract';
import { addLogSink, createLogState, createMemoryLogSink, getMemoryLogSinkEntries } from '@flighthq/log/contract';
import type { LogEntry } from '@flighthq/log/contract';

import {
  areTriangleBatchGuardsEnabled,
  disableTriangleBatchGuards,
  enableTriangleBatchGuards,
} from './enableTriangleBatchGuards.ts';
import { computeTriangleBatchLocalBoundsRectangle, createTriangleBatch, resizeTriangleBatch } from './triangleBatch.ts';

afterEach(() => disableTriangleBatchGuards());

describe('areTriangleBatchGuardsEnabled', () => {
  it('tracks enable and disable', () => {
    expect(areTriangleBatchGuardsEnabled()).toBe(false);
    enableTriangleBatchGuards(createLogState(), 0);
    expect(areTriangleBatchGuardsEnabled()).toBe(true);
  });
});

describe('disableTriangleBatchGuards', () => {
  it('stops reporting', () => {
    enableTriangleBatchGuards(createLogState(), 0);
    disableTriangleBatchGuards();
    expect(areTriangleBatchGuardsEnabled()).toBe(false);
  });
});

describe('enableTriangleBatchGuards', () => {
  it('warns once about a partial trailing triangle', () => {
    const logState = createLogState();
    const memory = createMemoryLogSink(8);
    addLogSink(logState, memory.sink);
    enableTriangleBatchGuards(logState, 0);
    const batch = createTriangleBatch();
    resizeTriangleBatch(batch, 3, 4);
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    computeTriangleBatchLocalBoundsRectangle(createRectangle(), batch);
    const entries: LogEntry[] = [];
    getMemoryLogSinkEntries(entries, memory);
    expect(entries).toHaveLength(1);
    expect(JSON.stringify(entries[0])).toContain('past its last whole triangle');
  });
});
