import type { CollisionTimeOfImpact2D as CollisionTimeOfImpact2DRaw } from '@flighthq/collision/contract';
import { createCollisionTimeOfImpact2D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionTimeOfImpact2D extends Entity {
  declare readonly raw: CollisionTimeOfImpact2DRaw;

  constructor(raw: CollisionTimeOfImpact2DRaw = createCollisionTimeOfImpact2D()) {
    super(raw);
  }

  static create(): CollisionTimeOfImpact2D {
    return new CollisionTimeOfImpact2D(createCollisionTimeOfImpact2D());
  }

  static override from(raw: CollisionTimeOfImpact2DRaw): CollisionTimeOfImpact2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionTimeOfImpact2D(raw);
    if (wrapper instanceof CollisionTimeOfImpact2D) return wrapper;
    throw new TypeError('Cannot create CollisionTimeOfImpact2D: the entity already has a different wrapper');
  }

  get fraction(): number {
    return this.raw.fraction;
  }

  set fraction(value: number) {
    this.raw.fraction = value;
  }

  get normalX(): number {
    return this.raw.normalX;
  }

  set normalX(value: number) {
    this.raw.normalX = value;
  }

  get normalY(): number {
    return this.raw.normalY;
  }

  set normalY(value: number) {
    this.raw.normalY = value;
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
