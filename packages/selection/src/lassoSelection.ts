// Generated from crates/flight-selection/src/lasso_selection.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import type { NodeRef } from '@flighthq/node/contract';
import type { Path } from '@flighthq/path/contract';

import {
  appendLassoClose,
  appendLassoLineTo,
  appendLassoMoveTo,
  clearLassoPath,
  createLassoPath,
} from './pathCompat.ts';
import type { LassoSelection } from './selectionCompatTypes.ts';
import { lassoSelectionStateStore } from './types.ts';

function createLassoSelectionCore(): LassoSelection {
  let out: LassoSelection = allocateEntity<LassoSelection>();
  initializeLassoSelectionCore(out);
  return out;
}

function initializeLassoSelectionCore(out: LassoSelection): void {
  lassoSelectionStateStore.set(out, { active: false, path: createLassoPath() });
}

function addLassoSelectionPointCore(selection: LassoSelection, x: number, y: number): void {
  if (!lassoSelectionStateStore.get(selection)!.active) {
    return;
  }
  appendLassoLineTo(writeLassoPath(selection), x, y);
}

function beginLassoSelectionCore(selection: LassoSelection, startX: number, startY: number): void {
  lassoSelectionStateStore.get(selection)!.active = true;
  let path = writeLassoPath(selection);
  clearLassoPath(path);
  appendLassoMoveTo(path, startX, startY);
}

function endLassoSelectionCore(selection: LassoSelection): Path {
  if (lassoSelectionStateStore.get(selection)!.active) {
    appendLassoClose(writeLassoPath(selection));
  }
  lassoSelectionStateStore.get(selection)!.active = false;
  return lassoSelectionStateStore.get(selection)!.path;
}

function findNodesInLassoSelectionInto(
  out: NodeRef[],
  selection: Readonly<LassoSelection>,
  candidates: Readonly<NodeRef[]>,
): void {
  out.length = 0;
  const path = lassoSelectionStateStore.get(selection)!.path;
  if (path.data.length < 6) {
    return;
  }
  for (const candidate of candidates) {
    const bounds = getNodeLocalBoundsRectangle(candidate);
    const centerX = bounds.x + bounds.width / 2;
    const centerY = bounds.y + bounds.height / 2;
    if (isPointInPolygon(path.data, centerX, centerY)) {
      out.push(candidate);
    }
  }
}

function getLassoSelectionPathCore(selection: Readonly<LassoSelection>): Path {
  return lassoSelectionStateStore.get(selection)!.path;
}

function isPointInPolygon(points: Readonly<number[]>, x: number, y: number): boolean {
  let inside = false;
  const pointCount = Math.trunc(points.length / 2);
  let previousIndex = pointCount - 1;
  for (let currentIndex = 0; currentIndex < pointCount; currentIndex++) {
    const currentX = points[currentIndex * 2];
    const currentY = points[currentIndex * 2 + 1];
    const previousX = points[previousIndex * 2];
    const previousY = points[previousIndex * 2 + 1];
    if (isPointOnSegment(x, y, previousX, previousY, currentX, currentY)) {
      return true;
    }
    if (
      currentY > y !== previousY > y &&
      x < ((previousX - currentX) * (y - currentY)) / (previousY - currentY) + currentX
    ) {
      inside = !inside;
    }
    previousIndex = currentIndex;
  }
  return inside;
}

function isPointOnSegment(x: number, y: number, startX: number, startY: number, endX: number, endY: number): boolean {
  const cross = (x - startX) * (endY - startY) - (y - startY) * (endX - startX);
  const scale = Math.max(Math.max(1, Math.abs(endX - startX)), Math.abs(endY - startY));
  if (Math.abs(cross) > Number.EPSILON * scale * 16) {
    return false;
  }
  return (
    x >= Math.min(startX, endX) &&
    x <= Math.max(startX, endX) &&
    y >= Math.min(startY, endY) &&
    y <= Math.max(startY, endY)
  );
}

function writeLassoPath(selection: Readonly<LassoSelection>): Path {
  return lassoSelectionStateStore.get(selection)!.path;
}

export {
  addLassoSelectionPointCore,
  beginLassoSelectionCore,
  createLassoSelectionCore,
  endLassoSelectionCore,
  findNodesInLassoSelectionInto,
  getLassoSelectionPathCore,
  initializeLassoSelectionCore,
};
