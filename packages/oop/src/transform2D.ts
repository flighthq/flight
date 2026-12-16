import type { Transform2D as Transform2DRaw } from '@flighthq/geometry/contract';
import { createTransform2D } from '@flighthq/geometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Transform2D extends Entity {
  declare readonly raw: Transform2DRaw;

  constructor(raw: Transform2DRaw = createTransform2D()) {
    super(raw);
  }

  static create(
    x?: number,
    y?: number,
    rotation?: number,
    scaleX?: number,
    scaleY?: number,
    skewX?: number,
    skewY?: number,
    pivotX?: number,
    pivotY?: number,
  ): Transform2D {
    return new Transform2D(createTransform2D(x, y, rotation, scaleX, scaleY, skewX, skewY, pivotX, pivotY));
  }

  static override from(raw: Transform2DRaw): Transform2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Transform2D(raw);
    if (wrapper instanceof Transform2D) return wrapper;
    throw new TypeError('Cannot create Transform2D: the entity already has a different wrapper');
  }

  get pivotX(): number {
    return this.raw.pivotX;
  }

  set pivotX(value: number) {
    this.raw.pivotX = value;
  }

  get pivotY(): number {
    return this.raw.pivotY;
  }

  set pivotY(value: number) {
    this.raw.pivotY = value;
  }

  get rotation(): number {
    return this.raw.rotation;
  }

  set rotation(value: number) {
    this.raw.rotation = value;
  }

  get scaleX(): number {
    return this.raw.scaleX;
  }

  set scaleX(value: number) {
    this.raw.scaleX = value;
  }

  get scaleY(): number {
    return this.raw.scaleY;
  }

  set scaleY(value: number) {
    this.raw.scaleY = value;
  }

  get skewX(): number {
    return this.raw.skewX;
  }

  set skewX(value: number) {
    this.raw.skewX = value;
  }

  get skewY(): number {
    return this.raw.skewY;
  }

  set skewY(value: number) {
    this.raw.skewY = value;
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
