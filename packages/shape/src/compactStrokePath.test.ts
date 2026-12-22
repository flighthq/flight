import { appendPathClose, appendPathLineTo, appendPathMoveTo, createPath, flattenPath } from '@flighthq/path/contract';
import { PathCommand } from '@flighthq/path/contract';

import { compactStrokePath } from './compactStrokePath.ts';

describe('compactStrokePath', () => {
  it('converts an open centerline into a closed fill outline', () => {
    const centerline = createPath('nonZero');
    appendPathMoveTo(centerline, 0, 0);
    appendPathLineTo(centerline, 20, 0);

    const outline = compactStrokePath(centerline, { cap: 'square', width: 4 });

    expect(outline.commands[0]).toBe(PathCommand.MOVE_TO);
    expect(outline.commands.at(-1)).toBe(PathCommand.CLOSE);
    expect(outline.data).toContain(-2);
    expect(outline.data).toContain(22);
  });

  it('outlines a closed centerline as a ring of two loops of opposite winding', () => {
    const centerline = createPath('nonZero');
    appendPathMoveTo(centerline, 0, 0);
    appendPathLineTo(centerline, 40, 0);
    appendPathLineTo(centerline, 40, 20);
    appendPathLineTo(centerline, 0, 20);
    appendPathClose(centerline);

    const outline = compactStrokePath(centerline, { join: 'miter', width: 4 });
    const loops = flattenPath(outline, 0.1);

    expect(outline.commands.filter((command) => command === PathCommand.MOVE_TO)).toHaveLength(2);
    expect(outline.commands.filter((command) => command === PathCommand.CLOSE)).toHaveLength(2);
    // The closing edge is stroked: the left side of the ring reaches x = -2 along its whole height.
    expect(windingAt(loops, -1, 10)).not.toBe(0);
    expect(windingAt(loops, 1, 10)).not.toBe(0);
    expect(windingAt(loops, 20, 10)).toBe(0);
    expect(windingAt(loops, -3, 10)).toBe(0);
    expect(Math.sign(signedArea(loops[0]))).toBe(-Math.sign(signedArea(loops[1])));
  });

  it('returns an empty path for a centerline without a segment', () => {
    const centerline = createPath('nonZero');
    appendPathMoveTo(centerline, 0, 0);

    expect(compactStrokePath(centerline, { width: 4 }).commands).toEqual([]);
  });
});

function signedArea(points: readonly number[]): number {
  let area = 0;
  for (let k = 0; k + 1 < points.length; k += 2) {
    const next = (k + 2) % points.length;
    area += points[k] * points[next + 1] - points[next] * points[k + 1];
  }
  return area / 2;
}

// The nonzero winding number of the closed polygons `loops` at (x, y).
function windingAt(loops: readonly number[][], x: number, y: number): number {
  let winding = 0;
  for (const points of loops) {
    for (let k = 0; k + 1 < points.length; k += 2) {
      const next = (k + 2) % points.length;
      const [x0, y0, x1, y1] = [points[k], points[k + 1], points[next], points[next + 1]];
      const side = (x1 - x0) * (y - y0) - (x - x0) * (y1 - y0);
      if (y0 <= y && y1 > y && side > 0) winding++;
      else if (y0 > y && y1 <= y && side < 0) winding--;
    }
  }
  return winding;
}
