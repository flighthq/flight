import type { SpritesheetFrame as SpritesheetFrameRaw } from '@flighthq/spritesheet/contract';
import { createSpritesheetFrame } from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpritesheetFrame extends Entity {
  declare readonly raw: SpritesheetFrameRaw;

  constructor(raw: SpritesheetFrameRaw = createSpritesheetFrame()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetFrameRaw>): SpritesheetFrame {
    return new SpritesheetFrame(createSpritesheetFrame(obj));
  }

  static override from(raw: SpritesheetFrameRaw): SpritesheetFrame {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetFrame(raw);
    if (wrapper instanceof SpritesheetFrame) return wrapper;
    throw new TypeError('Cannot create SpritesheetFrame: the entity already has a different wrapper');
  }

  get id(): number {
    return this.raw.id;
  }

  set id(value: number) {
    this.raw.id = value;
  }

  get offsetX(): number {
    return this.raw.offsetX;
  }

  set offsetX(value: number) {
    this.raw.offsetX = value;
  }

  get offsetY(): number {
    return this.raw.offsetY;
  }

  set offsetY(value: number) {
    this.raw.offsetY = value;
  }

  get pivotX(): number | null {
    return this.raw.pivotX;
  }

  set pivotX(value: number | null) {
    this.raw.pivotX = value;
  }

  get pivotY(): number | null {
    return this.raw.pivotY;
  }

  set pivotY(value: number | null) {
    this.raw.pivotY = value;
  }

  get rotated(): boolean {
    return this.raw.rotated;
  }

  set rotated(value: boolean) {
    this.raw.rotated = value;
  }
}
