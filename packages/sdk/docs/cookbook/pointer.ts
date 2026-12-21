// Recipe: pointer input with the interaction manager.
//
// Input arrives through an explicit host ingress into an InputManager, and the interaction manager
// hit-tests it against the scene to dispatch per-node pointer signals. Pointer positions are local to
// the canvas in its logical units, wherever the page places or scales it, once the web ingress source
// is told the ratio the canvas was created with. The stage root is drawn at that ratio (setup.ts), so
// hit testing runs in device pixels and the pointer is scaled to match.
//
// In a browser, after setup.ts:
//
//   import { createWebInputIngressSource, webHostInputIngress } from '@flighthq/host-web';
//
//   const pointer = attachGamePointer(
//     webHostInputIngress,
//     createWebInputIngressSource(stage.canvas, stage.pixelRatio),
//     stage,
//   );
//   onNodePressed(pointer, target, () => console.log('hit'));
import type {
  HostInputIngressCapability,
  InputIngressSource,
  InputManager,
  InteractionManager,
  Node2D,
} from '@flighthq/sdk';
import {
  attachPointerInput,
  connectInputToInteraction,
  connectInteractionSignal,
  createInputManager,
  createInteractionManager,
  registerDefaultHitTests,
  registerDefaultShapeBoundsCommands,
  setNodeHitTestEnabled,
} from '@flighthq/sdk';

import type { GameStage } from './setup.ts';

export interface GamePointer {
  readonly input: InputManager;
  readonly interaction: InteractionManager<Node2D>;
}

/** Feeds pointer events from `source` into an interaction manager over the stage's scene. */
export function attachGamePointer(
  hostInputIngress: Readonly<HostInputIngressCapability>,
  source: Readonly<InputIngressSource>,
  stage: Readonly<GameStage>,
): GamePointer {
  // The built-in hit tests (shapes, bitmaps, text) test a node's bounds, and a shape's bounds come from
  // the bounds handlers of its drawing commands, which are registered separately. Without the second
  // call no press ever lands on a shape. Both are safe to call more than once.
  registerDefaultHitTests();
  registerDefaultShapeBoundsCommands();
  const input = createInputManager();
  attachPointerInput(hostInputIngress, input, source);
  const interaction = createInteractionManager<Node2D>(stage.root);
  connectInputToInteraction(input, interaction, stage.pixelRatio);
  return { input, interaction };
}

/** Calls `onPress` whenever a pointer goes down on `node`. */
export function onNodePressed(pointer: Readonly<GamePointer>, node: Node2D, onPress: () => void): void {
  // Hit testing is opt-in per node, so a scene pays for it only where it is wanted.
  setNodeHitTestEnabled(node, true);
  connectInteractionSignal(pointer.interaction, node, 'onPointerDown', onPress);
}
