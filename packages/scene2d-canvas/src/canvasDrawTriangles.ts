import { expandShapeDrawTriangles, shapeBoundsDrawTriangles } from '@flighthq/shape/contract';
import type { ShapeCommandToken } from '@flighthq/shape/contract';

import {
  canvasBeginFill,
  canvasBeginGradientFill,
  canvasBeginTextureFill,
  canvasLineTo,
  canvasMoveTo,
} from './canvasShapeCommands.ts';
import type { CanvasShapeCommand } from './types/CanvasShape.ts';

// The canvas read path for the condensed `drawTriangles` command, opt-in: register it beside the vector
// commands on any state whose shapes carry triangles. That one registration also draws them on DOM, GL and
// WebGPU, which rasterize shapes through the canvas command set lent to them. Each surviving triangle is
// a separate fill in draw order (see `expandShapeDrawTriangles` for the antialiasing cracks and doubled
// strokes that follow from that); the expansion replays through the standard fill and path handlers.
export const canvasDrawTriangles: CanvasShapeCommand<'drawTriangles'> = {
  fillBounds: shapeBoundsDrawTriangles,
  key: 'drawTriangles',
  strokeBounds: shapeBoundsDrawTriangles,
  draw(context, state, buf, i) {
    const expanded = _expanded;
    expanded.length = 0;
    expandShapeDrawTriangles(expanded, buf as ShapeCommandToken[], i);
    let k = 0;
    while (k < expanded.length) {
      const handler = EXPANSION_HANDLERS[expanded[k] as string];
      handler.draw(context, state, expanded, k + 2);
      k += 2 + (expanded[k + 1] as number);
    }
    expanded.length = 0;
  },
};

// Every key an expansion can emit: the fill it reopens, and the closed path of each triangle.
const EXPANSION_HANDLERS: Readonly<Record<string, CanvasShapeCommand>> = {
  beginFill: canvasBeginFill,
  beginGradientFill: canvasBeginGradientFill,
  beginTextureFill: canvasBeginTextureFill,
  lineTo: canvasLineTo,
  moveTo: canvasMoveTo,
};

const _expanded: ShapeCommandToken[] = [];
