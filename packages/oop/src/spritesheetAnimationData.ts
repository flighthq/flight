import type {
  SpritesheetAnimationData as SpritesheetAnimationDataRaw,
  SpritesheetAnimationDirection,
} from '@flighthq/spritesheet/contract';
import { createSpritesheetAnimationData } from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpritesheetAnimationData extends Entity {
  declare readonly raw: SpritesheetAnimationDataRaw;

  constructor(raw: SpritesheetAnimationDataRaw = createSpritesheetAnimationData()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetAnimationDataRaw>): SpritesheetAnimationData {
    return new SpritesheetAnimationData(createSpritesheetAnimationData(obj));
  }

  static override from(raw: SpritesheetAnimationDataRaw): SpritesheetAnimationData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetAnimationData(raw);
    if (wrapper instanceof SpritesheetAnimationData) return wrapper;
    throw new TypeError('Cannot create SpritesheetAnimationData: the entity already has a different wrapper');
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

  get frameNames(): string[] {
    return this.raw.frameNames;
  }

  set frameNames(value: string[]) {
    this.raw.frameNames = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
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
}
