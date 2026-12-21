// @vitest-environment jsdom
import { createWebInputIngressSource, webHostCanvas, webHostInputIngress } from '@flighthq/host-web';
import type { Shape } from '@flighthq/sdk';
import {
  addNodeChild,
  appendShapeBeginFill,
  appendShapeCircle,
  appendShapeEndFill,
  createShape,
  invalidateNodeLocalTransform,
} from '@flighthq/sdk';

import { attachGamePointer, onNodePressed } from './pointer.ts';
import type { GameStage } from './setup.ts';
import { createGameStage, renderGameStage } from './setup.ts';

describe('attachGamePointer', () => {
  it('connects canvas pointer events to the interaction manager over the stage', () => {
    const stage = createGameStage(webHostCanvas, 480, 320, 1);
    const pointer = attachGamePointer(webHostInputIngress, createWebInputIngressSource(stage.canvas, 1), stage);

    expect(pointer.interaction).toBeDefined();
    expect(pointer.input).toBeDefined();
  });
});

describe('onNodePressed', () => {
  it.each([1, 2])('calls back for a press on the node and not beside it, at pixel ratio %i', (pixelRatio) => {
    const { pressed, stage } = createPressableStage(pixelRatio);

    pressAt(stage, 300, 300);
    expect(pressed).toHaveBeenCalledTimes(0);

    pressAt(stage, 105, 98);
    expect(pressed).toHaveBeenCalledTimes(1);
  });
});

function createPressableStage(pixelRatio: number): { pressed: () => void; stage: GameStage; target: Shape } {
  const stage = createGameStage(webHostCanvas, 480, 320, pixelRatio);
  document.body.appendChild(stage.canvas);
  const target = createShape();
  appendShapeBeginFill(target, 0xf1c40fff);
  appendShapeCircle(target, 0, 0, 20);
  appendShapeEndFill(target);
  target.x = 100;
  target.y = 100;
  invalidateNodeLocalTransform(target);
  addNodeChild(stage.root, target);
  renderGameStage(stage);

  const pointer = attachGamePointer(webHostInputIngress, createWebInputIngressSource(stage.canvas, pixelRatio), stage);
  const pressed = vi.fn();
  onNodePressed(pointer, target, pressed);
  return { pressed, stage, target };
}

// A press at (x, y) in the canvas's logical pixels. jsdom lays nothing out, so the canvas sits at the
// page origin and client coordinates are canvas coordinates.
function pressAt(stage: Readonly<GameStage>, x: number, y: number): void {
  const event = new Event('pointerdown', { bubbles: true, cancelable: true });
  Object.defineProperties(event, {
    button: { value: 0 },
    buttons: { value: 1 },
    clientX: { value: x },
    clientY: { value: y },
    isPrimary: { value: true },
    pointerId: { value: 1 },
    pointerType: { value: 'mouse' },
  });
  stage.canvas.dispatchEvent(event);
}
