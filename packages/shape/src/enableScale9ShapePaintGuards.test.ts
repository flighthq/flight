import type { LogState } from '@flighthq/log/contract';
import { addLogSink, createLogState, createMemoryLogSink, getMemoryLogSinkEntries } from '@flighthq/log/contract';
import type { LogEntry } from '@flighthq/log/contract';

import type { ShapeCommandToken } from './contract.shape-types.ts';
import {
  areScale9ShapePaintGuardsEnabled,
  disableScale9ShapePaintGuards,
  enableScale9ShapePaintGuards,
} from './enableScale9ShapePaintGuards.ts';
import { createShapeScale9MapperFromGrid, mapScale9ShapeCommands } from './scale9ShapeCommands.ts';
import { registerScale9ShapePaintCommands, unregisterScale9ShapePaintCommand } from './scale9ShapePaint.ts';

let logState: LogState;

beforeEach(() => {
  logState = createLogState();
});

afterEach(() => {
  disableScale9ShapePaintGuards();
  unregisterScale9ShapePaintCommand('beginGradientFill');
  unregisterScale9ShapePaintCommand('beginTextureFill');
  unregisterScale9ShapePaintCommand('lineGradientStyle');
  unregisterScale9ShapePaintCommand('lineTextureStyle');
});

describe('areScale9ShapePaintGuardsEnabled', () => {
  it('reports whether the module guard is installed', () => {
    expect(areScale9ShapePaintGuardsEnabled()).toBe(false);
    enableScale9ShapePaintGuards(logState, 0);
    expect(areScale9ShapePaintGuardsEnabled()).toBe(true);
  });
});

describe('disableScale9ShapePaintGuards', () => {
  it('restores the silent production default', () => {
    enableScale9ShapePaintGuards(logState, 0);
    disableScale9ShapePaintGuards();
    expect(captureLog(mapPanel)).toHaveLength(0);
  });
});

describe('enableScale9ShapePaintGuards', () => {
  it('names the unmapped paint once and points to the explanation query', () => {
    enableScale9ShapePaintGuards(logState, 0);
    const entries = captureLog(() => {
      mapPanel();
      mapPanel();
    });
    expect(entries.map((entry) => (entry.data as Record<string, unknown>).unmappedPaint)).toEqual([
      'split',
      'beginGradientFill',
    ]);
    for (const entry of entries) {
      expect(entry.channel).toBe('shape');
      expect(String((entry.data as Record<string, unknown>).message)).toContain('explainScale9ShapePaint');
    }
  });

  it('names a refused radial stroke once and points to the explanation query', () => {
    registerScale9ShapePaintCommands();
    enableScale9ShapePaintGuards(logState, 0);
    const entries = captureLog(() => {
      mapRadialOutline('none');
      mapRadialOutline('none');
    });
    expect(entries.map((entry) => (entry.data as Record<string, unknown>).refusedPaint)).toEqual(['lineGradientStyle']);
    expect(String((entries[0].data as Record<string, unknown>).message)).toContain('explainScale9ShapePaint');
    expect(captureLog(() => mapRadialOutline('normal'))).toHaveLength(0);
  });

  it('names geometry the split cannot cut once and points to the explanation query', () => {
    registerScale9ShapePaintCommands();
    enableScale9ShapePaintGuards(logState, 0);
    const entries = captureLog(() => {
      mapTriangles();
      mapTriangles();
    });
    expect(entries.map((entry) => (entry.data as Record<string, unknown>).unsplitGeometry)).toEqual(['drawTriangles']);
    expect(String((entries[0].data as Record<string, unknown>).message)).toContain('explainScale9ShapePaint');
  });

  it('stays silent once paint is registered', () => {
    registerScale9ShapePaintCommands();
    enableScale9ShapePaintGuards(logState, 0);
    expect(captureLog(mapPanel)).toHaveLength(0);
  });
});

function captureLog(run: () => void): readonly LogEntry[] {
  const sink = createMemoryLogSink(8);
  addLogSink(logState, sink.sink);
  run();
  const entries: LogEntry[] = [];
  getMemoryLogSinkEntries(entries, sink);
  return entries;
}

function mapPanel(): void {
  const source: ShapeCommandToken[] = [
    'beginGradientFill',
    7,
    'linear',
    [0x000000ff],
    [0],
    null,
    'pad',
    'rgb',
    0,
    'drawRectangle',
    4,
    0,
    0,
    100,
    100,
    'endFill',
    0,
  ];
  const mapper = createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: 100, height: 100 },
    { x: 20, y: 20, width: 60, height: 60 },
    4,
    2,
  )!;
  mapScale9ShapeCommands([], source, mapper);
}

function mapTriangles(): void {
  const source: ShapeCommandToken[] = [
    'beginGradientFill',
    7,
    'linear',
    [0x000000ff],
    [0],
    null,
    'pad',
    'rgb',
    0,
    'drawTriangles',
    4,
    [0, 0, 100, 0, 0, 100],
    null,
    null,
    'none',
    'endFill',
    0,
  ];
  const mapper = createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: 100, height: 100 },
    { x: 20, y: 20, width: 60, height: 60 },
    4,
    2,
  )!;
  mapScale9ShapeCommands([], source, mapper);
}

function mapRadialOutline(scaleMode: string): void {
  const source: ShapeCommandToken[] = [
    'lineGradientStyle',
    13,
    3,
    'radial',
    [0x000000ff, 0xffffffff],
    [0, 255],
    null,
    'pad',
    'rgb',
    0,
    false,
    scaleMode,
    'none',
    'round',
    3,
    'drawRectangle',
    4,
    0,
    0,
    100,
    100,
  ];
  const mapper = createShapeScale9MapperFromGrid(
    { x: 0, y: 0, width: 100, height: 100 },
    { x: 20, y: 20, width: 60, height: 60 },
    4,
    2,
  )!;
  mapScale9ShapeCommands([], source, mapper);
}
