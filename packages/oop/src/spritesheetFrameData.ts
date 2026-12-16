import type { SpritesheetFrameData as SpritesheetFrameDataRaw } from '@flighthq/spritesheet/contract';
import { createSpritesheetFrameData } from '@flighthq/spritesheet/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpritesheetFrameData extends Entity {
  declare readonly raw: SpritesheetFrameDataRaw;

  constructor(raw: SpritesheetFrameDataRaw = createSpritesheetFrameData()) {
    super(raw);
  }

  static create(obj?: Partial<SpritesheetFrameDataRaw>): SpritesheetFrameData {
    return new SpritesheetFrameData(createSpritesheetFrameData(obj));
  }

  static override from(raw: SpritesheetFrameDataRaw): SpritesheetFrameData {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpritesheetFrameData(raw);
    if (wrapper instanceof SpritesheetFrameData) return wrapper;
    throw new TypeError('Cannot create SpritesheetFrameData: the entity already has a different wrapper');
  }

  get height(): number {
    return this.raw.height;
  }

  set height(value: number) {
    this.raw.height = value;
  }

  get name(): string {
    return this.raw.name;
  }

  set name(value: string) {
    this.raw.name = value;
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

  get sourceHeight(): number {
    return this.raw.sourceHeight;
  }

  set sourceHeight(value: number) {
    this.raw.sourceHeight = value;
  }

  get sourceWidth(): number {
    return this.raw.sourceWidth;
  }

  set sourceWidth(value: number) {
    this.raw.sourceWidth = value;
  }

  get width(): number {
    return this.raw.width;
  }

  set width(value: number) {
    this.raw.width = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }
}
