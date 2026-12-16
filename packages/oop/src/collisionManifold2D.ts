import type { CollisionManifold2D as CollisionManifold2DRaw } from '@flighthq/collision/contract';
import { clearCollisionManifold2D, createCollisionManifold2D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionManifold2D extends Entity {
  declare readonly raw: CollisionManifold2DRaw;

  constructor(raw: CollisionManifold2DRaw = createCollisionManifold2D()) {
    super(raw);
  }

  static create(): CollisionManifold2D {
    return new CollisionManifold2D(createCollisionManifold2D());
  }

  static override from(raw: CollisionManifold2DRaw): CollisionManifold2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionManifold2D(raw);
    if (wrapper instanceof CollisionManifold2D) return wrapper;
    throw new TypeError('Cannot create CollisionManifold2D: the entity already has a different wrapper');
  }

  get depth(): number {
    return this.raw.depth;
  }

  set depth(value: number) {
    this.raw.depth = value;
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

  get overlapping(): boolean {
    return this.raw.overlapping;
  }

  set overlapping(value: boolean) {
    this.raw.overlapping = value;
  }

  clear(): this {
    clearCollisionManifold2D(this.raw);
    return this;
  }
}
