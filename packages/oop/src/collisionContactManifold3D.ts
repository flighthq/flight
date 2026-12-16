import type {
  CollisionContactManifold3D as CollisionContactManifold3DRaw,
  CollisionContactPoint3D,
} from '@flighthq/collision/contract';
import { clearCollisionContactManifold3D, createCollisionContactManifold3D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionContactManifold3D extends Entity {
  declare readonly raw: CollisionContactManifold3DRaw;

  constructor(raw: CollisionContactManifold3DRaw = createCollisionContactManifold3D()) {
    super(raw);
  }

  static create(): CollisionContactManifold3D {
    return new CollisionContactManifold3D(createCollisionContactManifold3D());
  }

  static override from(raw: CollisionContactManifold3DRaw): CollisionContactManifold3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionContactManifold3D(raw);
    if (wrapper instanceof CollisionContactManifold3D) return wrapper;
    throw new TypeError('Cannot create CollisionContactManifold3D: the entity already has a different wrapper');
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

  get normalZ(): number {
    return this.raw.normalZ;
  }

  set normalZ(value: number) {
    this.raw.normalZ = value;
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

  get points(): CollisionContactPoint3D[] {
    return this.raw.points;
  }

  set points(value: CollisionContactPoint3D[]) {
    this.raw.points = value;
  }

  clear(): this {
    clearCollisionContactManifold3D(this.raw);
    return this;
  }
}
