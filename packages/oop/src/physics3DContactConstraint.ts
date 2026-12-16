import type {
  Physics3DContactConstraint as Physics3DContactConstraintRaw,
  Physics3DContactConstraintPoint as Physics3DContactConstraintPointRaw,
} from '@flighthq/physics3d/contract';
import { createPhysics3DContactConstraint } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DContactConstraint extends Entity {
  declare readonly raw: Physics3DContactConstraintRaw;

  constructor(raw: Physics3DContactConstraintRaw = createPhysics3DContactConstraint()) {
    super(raw);
  }

  static create(): Physics3DContactConstraint {
    return new Physics3DContactConstraint(createPhysics3DContactConstraint());
  }

  static override from(raw: Physics3DContactConstraintRaw): Physics3DContactConstraint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DContactConstraint(raw);
    if (wrapper instanceof Physics3DContactConstraint) return wrapper;
    throw new TypeError('Cannot create Physics3DContactConstraint: the entity already has a different wrapper');
  }

  get contact(): number {
    return this.raw.contact;
  }

  set contact(value: number) {
    this.raw.contact = value;
  }

  get pointCount(): number {
    return this.raw.pointCount;
  }

  set pointCount(value: number) {
    this.raw.pointCount = value;
  }

  get points(): Physics3DContactConstraintPointRaw[] {
    return this.raw.points;
  }

  set points(value: Physics3DContactConstraintPointRaw[]) {
    this.raw.points = value;
  }

  get tangent0X(): number {
    return this.raw.tangent0X;
  }

  set tangent0X(value: number) {
    this.raw.tangent0X = value;
  }

  get tangent0Y(): number {
    return this.raw.tangent0Y;
  }

  set tangent0Y(value: number) {
    this.raw.tangent0Y = value;
  }

  get tangent0Z(): number {
    return this.raw.tangent0Z;
  }

  set tangent0Z(value: number) {
    this.raw.tangent0Z = value;
  }

  get tangent1X(): number {
    return this.raw.tangent1X;
  }

  set tangent1X(value: number) {
    this.raw.tangent1X = value;
  }

  get tangent1Y(): number {
    return this.raw.tangent1Y;
  }

  set tangent1Y(value: number) {
    this.raw.tangent1Y = value;
  }

  get tangent1Z(): number {
    return this.raw.tangent1Z;
  }

  set tangent1Z(value: number) {
    this.raw.tangent1Z = value;
  }
}
