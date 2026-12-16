import type { Physics3DContactConstraintPoint as Physics3DContactConstraintPointRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DContactConstraintPoint } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DContactConstraintPoint extends Entity {
  declare readonly raw: Physics3DContactConstraintPointRaw;

  constructor(raw: Physics3DContactConstraintPointRaw = createPhysics3DContactConstraintPoint()) {
    super(raw);
  }

  static create(): Physics3DContactConstraintPoint {
    return new Physics3DContactConstraintPoint(createPhysics3DContactConstraintPoint());
  }

  static override from(raw: Physics3DContactConstraintPointRaw): Physics3DContactConstraintPoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DContactConstraintPoint(raw);
    if (wrapper instanceof Physics3DContactConstraintPoint) return wrapper;
    throw new TypeError('Cannot create Physics3DContactConstraintPoint: the entity already has a different wrapper');
  }

  get bias(): number {
    return this.raw.bias;
  }

  set bias(value: number) {
    this.raw.bias = value;
  }

  get featureId(): number {
    return this.raw.featureId;
  }

  set featureId(value: number) {
    this.raw.featureId = value;
  }

  get normalImpulse(): number {
    return this.raw.normalImpulse;
  }

  set normalImpulse(value: number) {
    this.raw.normalImpulse = value;
  }

  get normalMass(): number {
    return this.raw.normalMass;
  }

  set normalMass(value: number) {
    this.raw.normalMass = value;
  }

  get tangentImpulse0(): number {
    return this.raw.tangentImpulse0;
  }

  set tangentImpulse0(value: number) {
    this.raw.tangentImpulse0 = value;
  }

  get tangentImpulse1(): number {
    return this.raw.tangentImpulse1;
  }

  set tangentImpulse1(value: number) {
    this.raw.tangentImpulse1 = value;
  }

  get tangentMass0(): number {
    return this.raw.tangentMass0;
  }

  set tangentMass0(value: number) {
    this.raw.tangentMass0 = value;
  }

  get tangentMass1(): number {
    return this.raw.tangentMass1;
  }

  set tangentMass1(value: number) {
    this.raw.tangentMass1 = value;
  }
}
