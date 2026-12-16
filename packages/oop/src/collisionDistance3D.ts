import type { CollisionDistance3D as CollisionDistance3DRaw, CollisionShape3D } from '@flighthq/collision/contract';
import { createCollisionDistance3D, writeCollisionDistance3D } from '@flighthq/collision/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class CollisionDistance3D extends Entity {
  declare readonly raw: CollisionDistance3DRaw;

  constructor(raw: CollisionDistance3DRaw = createCollisionDistance3D()) {
    super(raw);
  }

  static create(): CollisionDistance3D {
    return new CollisionDistance3D(createCollisionDistance3D());
  }

  static override from(raw: CollisionDistance3DRaw): CollisionDistance3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new CollisionDistance3D(raw);
    if (wrapper instanceof CollisionDistance3D) return wrapper;
    throw new TypeError('Cannot create CollisionDistance3D: the entity already has a different wrapper');
  }

  get directionX(): number {
    return this.raw.directionX;
  }

  set directionX(value: number) {
    this.raw.directionX = value;
  }

  get directionY(): number {
    return this.raw.directionY;
  }

  set directionY(value: number) {
    this.raw.directionY = value;
  }

  get directionZ(): number {
    return this.raw.directionZ;
  }

  set directionZ(value: number) {
    this.raw.directionZ = value;
  }

  get distance(): number {
    return this.raw.distance;
  }

  set distance(value: number) {
    this.raw.distance = value;
  }

  get overlapping(): boolean {
    return this.raw.overlapping;
  }

  set overlapping(value: boolean) {
    this.raw.overlapping = value;
  }

  get pointAX(): number {
    return this.raw.pointAX;
  }

  set pointAX(value: number) {
    this.raw.pointAX = value;
  }

  get pointAY(): number {
    return this.raw.pointAY;
  }

  set pointAY(value: number) {
    this.raw.pointAY = value;
  }

  get pointAZ(): number {
    return this.raw.pointAZ;
  }

  set pointAZ(value: number) {
    this.raw.pointAZ = value;
  }

  get pointBX(): number {
    return this.raw.pointBX;
  }

  set pointBX(value: number) {
    this.raw.pointBX = value;
  }

  get pointBY(): number {
    return this.raw.pointBY;
  }

  set pointBY(value: number) {
    this.raw.pointBY = value;
  }

  get pointBZ(): number {
    return this.raw.pointBZ;
  }

  set pointBZ(value: number) {
    this.raw.pointBZ = value;
  }

  write(
    a: Readonly<CollisionShape3D>,
    b: Readonly<CollisionShape3D>,
    offsetX?: number,
    offsetY?: number,
    offsetZ?: number,
  ): boolean {
    return writeCollisionDistance3D(a, b, this.raw, offsetX, offsetY, offsetZ);
  }
}
