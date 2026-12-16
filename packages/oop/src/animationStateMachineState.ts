import type {
  AnimationBlendTree as AnimationBlendTreeRaw,
  AnimationStateMachineState as AnimationStateMachineStateRaw,
} from '@flighthq/animation/contract';
import { createAnimationStateMachineState } from '@flighthq/animation/contract';

import { AnimationBlendTree } from './animationBlendTree.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationStateMachineState extends Entity {
  declare readonly raw: AnimationStateMachineStateRaw;

  constructor(raw: AnimationStateMachineStateRaw) {
    super(raw);
  }

  static create(name: string, blendTree: AnimationBlendTree | AnimationBlendTreeRaw): AnimationStateMachineState {
    return new AnimationStateMachineState(
      createAnimationStateMachineState(name, blendTree instanceof Entity ? blendTree.raw : blendTree),
    );
  }

  static override from(raw: AnimationStateMachineStateRaw): AnimationStateMachineState {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationStateMachineState(raw);
    if (wrapper instanceof AnimationStateMachineState) return wrapper;
    throw new TypeError('Cannot create AnimationStateMachineState: the entity already has a different wrapper');
  }

  get blendTree(): AnimationBlendTree {
    const raw = this.raw.blendTree;
    return AnimationBlendTree.from(raw);
  }

  set blendTree(value: AnimationBlendTree | AnimationBlendTreeRaw) {
    this.raw.blendTree = value instanceof Entity ? value.raw : value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
  }
}
