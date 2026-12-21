import { lerpColor } from '@flighthq/sdk';
import type { Shape } from '@flighthq/sdk';

import { createHealthBar, drawHealthBar } from './redraw.ts';

describe('createHealthBar', () => {
  it('draws a full bar: the track and a fill as wide as the bar', () => {
    const bar = createHealthBar(120, 12);

    expect(getRectangles(bar)).toEqual([
      [0, 0, 120, 12],
      [0, 0, 120, 12],
    ]);
    expect(getFillColors(bar)).toEqual([0x00000080, 0x2ecc71ff]);
  });
});

describe('drawHealthBar', () => {
  it('replaces the drawing instead of adding to it', () => {
    const bar = createHealthBar(120, 12);
    const commandCount = bar.data.commands.length;

    drawHealthBar(bar, 120, 12, 0.25);
    drawHealthBar(bar, 120, 12, 0.25);

    expect(bar.data.commands.length).toBe(commandCount);
    expect(getRectangles(bar)).toEqual([
      [0, 0, 120, 12],
      [0, 0, 30, 12],
    ]);
    expect(getFillColors(bar)).toEqual([0x00000080, lerpColor(0xe74c3cff, 0x2ecc71ff, 0.25)]);
  });

  it('ends the outline before the fill so the fill has no stroke', () => {
    const bar = createHealthBar(120, 12);
    const names = getCommandNames(bar);

    expect(names.indexOf('endStroke')).toBeGreaterThan(names.indexOf('lineStyle'));
    expect(names.indexOf('endStroke')).toBeLessThan(names.lastIndexOf('beginFill'));
  });

  it('draws only the track when empty, and clamps the fraction', () => {
    const bar = createHealthBar(120, 12);

    drawHealthBar(bar, 120, 12, -1);
    expect(getRectangles(bar)).toEqual([[0, 0, 120, 12]]);

    drawHealthBar(bar, 120, 12, 3);
    expect(getRectangles(bar)[1]).toEqual([0, 0, 120, 12]);
  });
});

function getCommandNames(shape: Readonly<Shape>): string[] {
  const names: string[] = [];
  const commands = shape.data.commands;
  for (let i = 0; i < commands.length; i += (commands[i + 1] as number) + 2) names.push(commands[i] as string);
  return names;
}

function getCommandArguments(shape: Readonly<Shape>, name: string): unknown[][] {
  const found: unknown[][] = [];
  const commands = shape.data.commands;
  for (let i = 0; i < commands.length; i += (commands[i + 1] as number) + 2) {
    if (commands[i] === name) found.push(commands.slice(i + 2, i + 2 + (commands[i + 1] as number)));
  }
  return found;
}

function getFillColors(shape: Readonly<Shape>): unknown[] {
  return getCommandArguments(shape, 'beginFill').map((args) => args[0]);
}

function getRectangles(shape: Readonly<Shape>): unknown[][] {
  return getCommandArguments(shape, 'drawRectangle');
}
