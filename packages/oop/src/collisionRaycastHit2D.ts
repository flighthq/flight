import type { CollisionRaycastHit2D as CollisionRaycastHit2DRaw } from '@flighthq/collision/contract';
import { createCollisionRaycastHit2D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionRaycastHit2D extends Entity {
  declare readonly raw: CollisionRaycastHit2DRaw;

  constructor(raw: CollisionRaycastHit2DRaw = createCollisionRaycastHit2D()) {
    super(raw);
  }

  static create(): CollisionRaycastHit2D {
    return new CollisionRaycastHit2D(createCollisionRaycastHit2D());
  }

  static override from(raw: CollisionRaycastHit2DRaw): CollisionRaycastHit2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionRaycastHit2D(raw);
    if (wrapper instanceof CollisionRaycastHit2D) return wrapper;
    throw new TypeError('Cannot create CollisionRaycastHit2D: the entity already has a different wrapper');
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
