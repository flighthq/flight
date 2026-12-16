import type { Physics3DContactPoint as Physics3DContactPointRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DContactPoint } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DContactPoint extends Entity {
  declare readonly raw: Physics3DContactPointRaw;

  constructor(raw: Physics3DContactPointRaw = createPhysics3DContactPoint()) {
    super(raw);
  }

  static create(): Physics3DContactPoint {
    return new Physics3DContactPoint(createPhysics3DContactPoint());
  }

  static override from(raw: Physics3DContactPointRaw): Physics3DContactPoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DContactPoint(raw);
    if (wrapper instanceof Physics3DContactPoint) return wrapper;
    throw new TypeError('Cannot create Physics3DContactPoint: the entity already has a different wrapper');
  }

  get depth(): number {
    return this.raw.depth;
  }

  set depth(value: number) {
    this.raw.depth = value;
  }

  get featureId(): number {
    return this.raw.featureId;
  }

  set featureId(value: number) {
    this.raw.featureId = value;
  }

  get rAX(): number {
    return this.raw.rAX;
  }

  set rAX(value: number) {
    this.raw.rAX = value;
  }

  get rAY(): number {
    return this.raw.rAY;
  }

  set rAY(value: number) {
    this.raw.rAY = value;
  }

  get rAZ(): number {
    return this.raw.rAZ;
  }

  set rAZ(value: number) {
    this.raw.rAZ = value;
  }

  get rBX(): number {
    return this.raw.rBX;
  }

  set rBX(value: number) {
    this.raw.rBX = value;
  }

  get rBY(): number {
    return this.raw.rBY;
  }

  set rBY(value: number) {
    this.raw.rBY = value;
  }

  get rBZ(): number {
    return this.raw.rBZ;
  }

  set rBZ(value: number) {
    this.raw.rBZ = value;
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
