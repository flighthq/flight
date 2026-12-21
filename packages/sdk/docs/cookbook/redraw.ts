// Recipe: a shape that is cleared and redrawn when its value changes.
//
// A Shape keeps the drawing commands appended to it and replays them every frame, so a static shape is
// drawn once and left alone. To change what it shows, clear its commands and append new ones; there is
// no need to create a new shape. Here a health bar redraws its fill whenever the health changes.
//
// Colours are packed 0xRRGGBBAA integers, alpha included (0x2ecc71ff is opaque green). packColor(r, g,
// b, a) builds one from channels in 0..1 and packOpaqueColor(0xRRGGBB) from a CSS-style hex value.
//
// In a browser, after setup.ts:
//
//   const bar = createHealthBar(120, 12);
//   addNodeChild(stage.root, bar);
//   drawHealthBar(bar, 120, 12, 0.25); // later, when health changes
import type { Shape } from '@flighthq/sdk';
import {
  appendShapeBeginFill,
  appendShapeEndFill,
  appendShapeEndStroke,
  appendShapeLineStyle,
  appendShapeRectangle,
  clearShapeCommands,
  createShape,
  lerpColor,
  packColor,
} from '@flighthq/sdk';

/** Creates a health bar shape drawn full. */
export function createHealthBar(width: number, height: number): Shape {
  const bar = createShape();
  drawHealthBar(bar, width, height, 1);
  return bar;
}

/** Replaces the bar's drawing with one showing `fraction` (0..1) of its width filled. */
export function drawHealthBar(bar: Shape, width: number, height: number, fraction: number): void {
  const filled = Math.max(0, Math.min(1, fraction));
  clearShapeCommands(bar);

  // Track: a translucent dark rectangle with a light outline. The stroke is ended before the fill so
  // the fill below is drawn without one; a stroke otherwise carries over to the fills that follow.
  appendShapeLineStyle(bar, 1, 0xffffff99);
  appendShapeBeginFill(bar, packColor(0, 0, 0, 0.5));
  appendShapeRectangle(bar, 0, 0, width, height);
  appendShapeEndFill(bar);
  appendShapeEndStroke(bar);

  // Fill: red when empty, green when full.
  if (filled > 0) {
    appendShapeBeginFill(bar, lerpColor(HEALTH_EMPTY_COLOR, HEALTH_FULL_COLOR, filled));
    appendShapeRectangle(bar, 0, 0, width * filled, height);
    appendShapeEndFill(bar);
  }
}

const HEALTH_EMPTY_COLOR = 0xe74c3cff;
const HEALTH_FULL_COLOR = 0x2ecc71ff;
