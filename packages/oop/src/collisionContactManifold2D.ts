import type {
  CollisionContactManifold2D as CollisionContactManifold2DRaw,
  CollisionContactPoint2D,
} from '@flighthq/collision/contract';
import { clearCollisionContactManifold2D, createCollisionContactManifold2D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionContactManifold2D extends Entity {
  declare readonly raw: CollisionContactManifold2DRaw;

  constructor(raw: CollisionContactManifold2DRaw = createCollisionContactManifold2D()) {
    super(raw);
  }

  static create(): CollisionContactManifold2D {
    return new CollisionContactManifold2D(createCollisionContactManifold2D());
  }

  static override from(raw: CollisionContactManifold2DRaw): CollisionContactManifold2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionContactManifold2D(raw);
    if (wrapper instanceof CollisionContactManifold2D) return wrapper;
    throw new TypeError('Cannot create CollisionContactManifold2D: the entity already has a different wrapper');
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

  get pointCount(): number {
    return this.raw.pointCount;
  }

  set pointCount(value: number) {
    this.raw.pointCount = value;
  }

  get points(): CollisionContactPoint2D[] {
    return this.raw.points;
  }

  set points(value: CollisionContactPoint2D[]) {
    this.raw.points = value;
  }

  clear(): this {
    clearCollisionContactManifold2D(this.raw);
    return this;
  }
}
