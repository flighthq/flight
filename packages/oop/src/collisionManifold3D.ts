import type { CollisionManifold3D as CollisionManifold3DRaw } from '@flighthq/collision/contract';
import { clearCollisionManifold3D, createCollisionManifold3D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionManifold3D extends Entity {
  declare readonly raw: CollisionManifold3DRaw;

  constructor(raw: CollisionManifold3DRaw = createCollisionManifold3D()) {
    super(raw);
  }

  static create(): CollisionManifold3D {
    return new CollisionManifold3D(createCollisionManifold3D());
  }

  static override from(raw: CollisionManifold3DRaw): CollisionManifold3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionManifold3D(raw);
    if (wrapper instanceof CollisionManifold3D) return wrapper;
    throw new TypeError('Cannot create CollisionManifold3D: the entity already has a different wrapper');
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

  clear(): this {
    clearCollisionManifold3D(this.raw);
    return this;
  }
}
