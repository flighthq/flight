import type {
  AnimationBlendTreeInput as AnimationBlendTreeInputRaw,
  AnimationPlayer as AnimationPlayerRaw,
} from '@flighthq/animation/contract';
import { createAnimationBlendTreeInput } from '@flighthq/animation/contract';

import { AnimationPlayer } from './animationPlayer.ts';
import { Entity, getEntityWrapperAs } from './entity.ts';

export class AnimationBlendTreeInput extends Entity {
  declare readonly raw: AnimationBlendTreeInputRaw;

  constructor(raw: AnimationBlendTreeInputRaw) {
    super(raw);
  }

  static create(
    player: AnimationPlayer | AnimationPlayerRaw,
    weight?: number,
    additive?: boolean,
  ): AnimationBlendTreeInput {
    return new AnimationBlendTreeInput(
      createAnimationBlendTreeInput(player instanceof Entity ? player.raw : player, weight, additive),
    );
  }

  static override from(raw: AnimationBlendTreeInputRaw): AnimationBlendTreeInput {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new AnimationBlendTreeInput(raw);
    if (wrapper instanceof AnimationBlendTreeInput) return wrapper;
    throw new TypeError('Cannot create AnimationBlendTreeInput: the entity already has a different wrapper');
  }

  get additive(): boolean {
    return this.raw.additive;
  }

  set additive(value: boolean) {
    this.raw.additive = value;
  }

  get player(): AnimationPlayer {
    const raw = this.raw.player;
    return AnimationPlayer.from(raw);
  }

  set player(value: AnimationPlayer | AnimationPlayerRaw) {
    this.raw.player = value instanceof Entity ? value.raw : value;
  }

  get weight(): number {
    return this.raw.weight;
  }

  set weight(value: number) {
    this.raw.weight = value;
  }
}
