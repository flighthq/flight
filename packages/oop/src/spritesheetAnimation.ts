import type {
  Spritesheet as SpritesheetRaw,
  SpritesheetAnimation as SpritesheetAnimationRaw,
  SpritesheetAnimationDirection,
  SpritesheetPlayer as SpritesheetPlayerRaw,
} from '@flighthq/spritesheet/contract';
import {
  createSpritesheetAnimation,
  createSpritesheetAnimationFromFrameNames,
  getSpritesheetAnimation,
  queueSpritesheetAnimation,
} from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Spritesheet } from './spritesheet.ts';
import type { SpritesheetPlayer } from './spritesheetPlayer.ts';

export class SpritesheetAnimation extends Entity {
  declare readonly raw: SpritesheetAnimationRaw;

  constructor(raw: SpritesheetAnimationRaw = createSpritesheetAnimation()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetAnimationRaw>): SpritesheetAnimation {
    return new SpritesheetAnimation(createSpritesheetAnimation(obj));
  }

  static createFromFrameNames(
    spritesheet: Spritesheet | Readonly<SpritesheetRaw>,
    pattern: string | RegExp,
    options?: Partial<
      Pick<
        SpritesheetAnimationRaw,
        'direction' | 'frameDuration' | 'frameDurations' | 'originX' | 'originY' | 'repeatCount'
      >
    >,
  ): SpritesheetAnimation | null {
    const raw = createSpritesheetAnimationFromFrameNames(
      spritesheet instanceof Entity ? spritesheet.raw : spritesheet,
      pattern,
      options,
    );
    return raw === null || raw === undefined ? raw : SpritesheetAnimation.from(raw);
  }

  static override from(raw: SpritesheetAnimationRaw): SpritesheetAnimation {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetAnimation(raw);
    if (wrapper instanceof SpritesheetAnimation) return wrapper;
    throw new TypeError('Cannot create SpritesheetAnimation: the entity already has a different wrapper');
  }

  static get(spritesheet: Spritesheet | SpritesheetRaw, label: string): SpritesheetAnimation | null {
    const raw = getSpritesheetAnimation(spritesheet instanceof Entity ? spritesheet.raw : spritesheet, label);
    return raw === null || raw === undefined ? raw : SpritesheetAnimation.from(raw);
  }

  get direction(): SpritesheetAnimationDirection {
    return this.raw.direction;
  }

  set direction(value: SpritesheetAnimationDirection) {
    this.raw.direction = value;
  }

  get frameDuration(): number {
    return this.raw.frameDuration;
  }

  set frameDuration(value: number) {
    this.raw.frameDuration = value;
  }

  get frameDurations(): number[] | null {
    return this.raw.frameDurations;
  }

  set frameDurations(value: number[] | null) {
    this.raw.frameDurations = value;
  }

  get frames(): number[] {
    return this.raw.frames;
  }

  set frames(value: number[]) {
    this.raw.frames = value;
  }

  get originX(): number {
    return this.raw.originX;
  }

  set originX(value: number) {
    this.raw.originX = value;
  }

  get originY(): number {
    return this.raw.originY;
  }

  set originY(value: number) {
    this.raw.originY = value;
  }

  get repeatCount(): number {
    return this.raw.repeatCount;
  }

  set repeatCount(value: number) {
    this.raw.repeatCount = value;
  }

  queue(player: SpritesheetPlayer | SpritesheetPlayerRaw): void {
    queueSpritesheetAnimation(player instanceof Entity ? player.raw : player, this.raw);
  }
}
