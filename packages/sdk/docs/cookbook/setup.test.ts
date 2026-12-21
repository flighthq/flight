// @vitest-environment jsdom
import { webHostCanvas } from '@flighthq/host-web';
import { addNodeChild, appendShapeBeginFill, appendShapeCircle, appendShapeEndFill, createShape } from '@flighthq/sdk';

import { createGameStage, renderGameStage } from './setup.ts';

describe('createGameStage', () => {
  it('creates a canvas at the pixel ratio and leaves the root unscaled', () => {
    const stage = createGameStage(webHostCanvas, 480, 320, 2);

    expect(stage.canvas).toBeInstanceOf(HTMLCanvasElement);
    expect(stage.canvas.width).toBe(960);
    expect(stage.canvas.height).toBe(640);
    expect([stage.view.width, stage.view.height, stage.view.pixelRatio]).toEqual([480, 320, 2]);
    expect([stage.view.renderTransform.a, stage.view.renderTransform.d]).toEqual([2, 2]);
    expect([stage.root.scaleX, stage.root.scaleY]).toEqual([1, 1]);
    expect(stage.canvas.style.cssText).toBe('');
  });
});

describe('renderGameStage', () => {
  it('clears the canvas and draws the scene through the preset renderers', () => {
    const stage = createGameStage(webHostCanvas, 480, 320, 1);
    const ball = createShape();
    appendShapeBeginFill(ball, 0x3d7fffff);
    appendShapeCircle(ball, 0, 0, 40);
    appendShapeEndFill(ball);
    addNodeChild(stage.root, ball);
    const context = stage.canvas.getContext('2d') as CanvasRenderingContext2D;
    const fills: string[] = [];
    vi.spyOn(context, 'fill').mockImplementation(() => fills.push(String(context.fillStyle)));
    const clears = vi.spyOn(context, 'fillRect');

    expect(renderGameStage(stage)).toBe(true);
    expect(clears).toHaveBeenCalled();
    expect(fills).toHaveLength(1);
  });
});
