import type { CollisionRaycastHit3D as CollisionRaycastHit3DRaw } from '@flighthq/collision/contract';
import { createCollisionRaycastHit3D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionRaycastHit3D extends Entity {
  declare readonly raw: CollisionRaycastHit3DRaw;

  constructor(raw: CollisionRaycastHit3DRaw = createCollisionRaycastHit3D()) {
    super(raw);
  }

  static create(): CollisionRaycastHit3D {
    return new CollisionRaycastHit3D(createCollisionRaycastHit3D());
  }

  static override from(raw: CollisionRaycastHit3DRaw): CollisionRaycastHit3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionRaycastHit3D(raw);
    if (wrapper instanceof CollisionRaycastHit3D) return wrapper;
    throw new TypeError('Cannot create CollisionRaycastHit3D: the entity already has a different wrapper');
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

  get normalZ(): number {
    return this.raw.normalZ;
  }

  set normalZ(value: number) {
    this.raw.normalZ = value;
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

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }
}
