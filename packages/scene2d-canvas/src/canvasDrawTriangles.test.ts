import {
  appendShapeBeginFill,
  appendShapeDrawTriangles,
  appendShapeRectangle,
  createShape,
} from '@flighthq/shape/contract';

import { canvasDrawTriangles } from './canvasDrawTriangles.ts';
import { renderCanvasShapeCommands } from './canvasShape.ts';
import { canvasShapeCommands, canvasTextureShapeCommands } from './canvasShapeCommands.ts';
import { registerCanvasShapeCommands } from './canvasShapeRegistry.ts';
import { createCanvasRenderState, createCanvasTextureResolvers } from './canvasTestSupport.ts';
import type { CanvasRenderState } from './types/CanvasRenderState.ts';

function makeTarget(withTriangles: boolean): {
  context: CanvasRenderingContext2D;
  draws: string[];
  state: CanvasRenderState;
} {
  const canvas = document.createElement('canvas');
  canvas.width = 64;
  canvas.height = 64;
  const state = createCanvasRenderState(canvas);
  const commands = [...canvasShapeCommands, ...canvasTextureShapeCommands];
  if (withTriangles) commands.push(canvasDrawTriangles);
  registerCanvasShapeCommands(state, commands);
  const context = canvas.getContext('2d') as CanvasRenderingContext2D;
  const draws: string[] = [];
  vi.spyOn(context, 'fill').mockImplementation(() => {
    draws.push(`fill ${String(context.fillStyle)}`);
  });
  vi.spyOn(context, 'moveTo').mockImplementation((x: number, y: number) => {
    draws.push(`moveTo ${x},${y}`);
  });
  vi.spyOn(context, 'rect').mockImplementation((x: number, y: number) => {
    draws.push(`rect ${x},${y}`);
  });
  return { context, draws, state };
}

const resolvers = createCanvasTextureResolvers();

describe('canvasDrawTriangles', () => {
  it('fills each triangle as its own fill, including overlapping opposite windings', () => {
    const { context, draws, state } = makeTarget(true);
    const shape = createShape();
    appendShapeBeginFill(shape, 0xff000080, 1);
    appendShapeDrawTriangles(shape, [0, 0, 10, 0, 0, 10, 0, 0, 0, 10, 10, 0]);
    renderCanvasShapeCommands(context, state, shape.data.commands, resolvers);
    const fills = draws.filter((entry) => entry.startsWith('fill'));
    expect(fills).toHaveLength(2);
    expect(draws.filter((entry) => entry.startsWith('moveTo'))).toEqual(['moveTo 0,0', 'moveTo 0,0']);
  });

  it('leaves a following rectangle on the caller fill as its own fill', () => {
    const { context, draws, state } = makeTarget(true);
    const shape = createShape();
    appendShapeBeginFill(shape, 0x00ff00ff, 1);
    appendShapeDrawTriangles(shape, [0, 0, 10, 0, 0, 10]);
    appendShapeRectangle(shape, 20, 20, 5, 5);
    renderCanvasShapeCommands(context, state, shape.data.commands, resolvers);
    const fills = draws.filter((entry) => entry.startsWith('fill'));
    expect(fills).toHaveLength(2);
    expect(fills[0]).toBe(fills[1]);
    // The rectangle lands after the triangle's fill, in the restored caller fill.
    expect(draws.slice(-2)).toEqual(['rect 20,20', fills[1]]);
  });

  it('draws nothing for triangles until it is registered', () => {
    const { context, draws, state } = makeTarget(false);
    const shape = createShape();
    appendShapeBeginFill(shape, 0x00ff00ff, 1);
    appendShapeDrawTriangles(shape, [0, 0, 10, 0, 0, 10]);
    renderCanvasShapeCommands(context, state, shape.data.commands, resolvers);
    expect(draws).toEqual([]);
  });

  it('carries the triangle bounds contribution', () => {
    expect(canvasDrawTriangles.key).toBe('drawTriangles');
    expect(canvasDrawTriangles.fillBounds).not.toBeNull();
    expect(canvasDrawTriangles.strokeBounds).not.toBeNull();
  });
});
