import { allocateEntity } from '@flighthq/entity/contract';
import type { EntityConstruction } from '@flighthq/entity/contract';
import type { TextFormat } from '@flighthq/textformat/contract';

import type { TextLayoutGroup, TextLayoutGroupRun } from './types.ts';

// Writes the group's tab-free runs into `out` and returns how many there are. A run's x is summed from
// the group's advances, so text after a tab lands on the layout's tab stop: a backend that drew the
// whole group at once would substitute its own tab width. Draw each run at the group origin plus x.
export function computeTextLayoutGroupRuns(
  out: TextLayoutGroupRun[],
  text: string,
  group: Readonly<TextLayoutGroup>,
): number {
  let count = 0;
  let x = 0;
  let runStart = -1;
  let runX = 0;
  let advance = 0;
  const push = (start: number, end: number, at: number): void => {
    const run = out[count];
    if (run === undefined) out[count] = { end, start, x: at };
    else {
      run.end = end;
      run.start = start;
      run.x = at;
    }
    count++;
  };
  for (let i = group.startIndex; i < group.endIndex; ) {
    const cp = text.codePointAt(i) ?? 0;
    if (cp === 9) {
      if (runStart >= 0) push(runStart, i, runX);
      runStart = -1;
    } else if (runStart < 0) {
      runStart = i;
      runX = x;
    }
    x += group.positions[advance] ?? 0;
    advance++;
    i += cp > 0xffff ? 2 : 1;
  }
  if (runStart >= 0) push(runStart, group.endIndex, runX);
  out.length = count;
  return count;
}

export function createTextLayoutGroup(format: TextFormat, startIndex = 0, endIndex = 0): TextLayoutGroup {
  const out = allocateEntity<TextLayoutGroup>();
  initializeTextLayoutGroup(out, format, startIndex, endIndex);
  return out;
}

export function initializeTextLayoutGroup(
  out: EntityConstruction<TextLayoutGroup>,
  format: TextFormat,
  startIndex = 0,
  endIndex = 0,
): void {
  out.ascent = 0;
  out.descent = 0;
  out.endIndex = endIndex;
  out.format = format;
  out.height = 0;
  out.leading = 0;
  out.lineIndex = 0;
  out.offsetX = 0;
  out.offsetY = 0;
  out.positions = [];
  out.startIndex = startIndex;
  out.width = 0;
}
