// Generated from crates/flight-selection/src/marquee_selection.rs by flight-compiler.
// Rust is authoritative; run `npm run generate` after changing it.

import { allocateEntity } from '@flighthq/entity/contract';
import { createRectangle, enclosesRectangle, intersectsRectangle } from '@flighthq/geometry/contract';
import type { Rectangle } from '@flighthq/geometry/contract';
import { getNodeLocalBoundsRectangle } from '@flighthq/node/contract';
import type { NodeRef } from '@flighthq/node/contract';

import type { MarqueeSelection } from './types.ts';
import { MarqueeSelectionMode } from './types.ts';
import { marqueeSelectionStateStore } from './types.ts';

function createMarqueeSelectionCore(): MarqueeSelection {
  let out: MarqueeSelection = allocateEntity<MarqueeSelection>();
  initializeMarqueeSelectionCore(out);
  return out;
}

function initializeMarqueeSelectionCore(out: MarqueeSelection): void {
  marqueeSelectionStateStore.set(out, {
    active: false,
    rectangle: createRectangle(0.0, 0.0, 0.0, 0.0),
    startX: 0.0,
    startY: 0.0,
  });
}

function beginMarqueeSelectionCore(selection: MarqueeSelection, startX: number, startY: number): void {
  marqueeSelectionStateStore.get(selection)!.active = true;
  marqueeSelectionStateStore.get(selection)!.startX = startX;
  marqueeSelectionStateStore.get(selection)!.startY = startY;
  setMarqueeRectangle(marqueeSelectionStateStore.get(selection)!.rectangle, startX, startY, startX, startY);
}

function endMarqueeSelectionCore(selection: MarqueeSelection): Readonly<Rectangle> {
  marqueeSelectionStateStore.get(selection)!.active = false;
  return marqueeSelectionStateStore.get(selection)!.rectangle;
}

function findNodesInMarqueeSelectionInto(
  out: NodeRef[],
  selection: Readonly<MarqueeSelection>,
  candidates: Readonly<NodeRef[]>,
  mode?: MarqueeSelectionMode,
): void {
  const mode_1 = mode ?? MarqueeSelectionMode.Intersect;
  out.length = 0;
  for (const candidate of candidates) {
    const bounds = getNodeLocalBoundsRectangle(candidate);
    const isMatch = (() => {
      const matchValue = mode_1;
      switch (matchValue) {
        case MarqueeSelectionMode.Contain:
          return (() => {
            return enclosesRectangle(marqueeSelectionStateStore.get(selection)!.rectangle, bounds);
          })();
        case MarqueeSelectionMode.Intersect:
          return (() => {
            return intersectsRectangle(marqueeSelectionStateStore.get(selection)!.rectangle, bounds);
          })();
      }
    })();
    if (isMatch) {
      out.push(candidate);
    }
  }
}

function getMarqueeRectangleCore(selection: Readonly<MarqueeSelection>): Readonly<Rectangle> {
  return marqueeSelectionStateStore.get(selection)!.rectangle;
}

function setMarqueeRectangle(rectangle: Rectangle, startX: number, startY: number, endX: number, endY: number): void {
  rectangle.x = Math.min(startX, endX);
  rectangle.y = Math.min(startY, endY);
  rectangle.width = Math.abs(endX - startX);
  rectangle.height = Math.abs(endY - startY);
}

function updateMarqueeSelectionCore(selection: MarqueeSelection, currentX: number, currentY: number): void {
  if (!marqueeSelectionStateStore.get(selection)!.active) {
    return;
  }
  setMarqueeRectangle(
    marqueeSelectionStateStore.get(selection)!.rectangle,
    marqueeSelectionStateStore.get(selection)!.startX,
    marqueeSelectionStateStore.get(selection)!.startY,
    currentX,
    currentY,
  );
}

export {
  beginMarqueeSelectionCore,
  createMarqueeSelectionCore,
  endMarqueeSelectionCore,
  findNodesInMarqueeSelectionInto,
  getMarqueeRectangleCore,
  initializeMarqueeSelectionCore,
  updateMarqueeSelectionCore,
};
