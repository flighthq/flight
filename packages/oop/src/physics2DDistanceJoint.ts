import type {
  Physics2DDistanceJoint as Physics2DDistanceJointRaw,
  Physics2DDistanceJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DDistanceJointKind, createPhysics2DDistanceJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DDistanceJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DDistanceJointKind, Physics2DDistanceJoint);
  }

  declare readonly raw: Physics2DDistanceJointRaw;

  constructor(raw: Physics2DDistanceJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DDistanceJointOptions>): Physics2DDistanceJoint {
    return new Physics2DDistanceJoint(createPhysics2DDistanceJoint(options));
  }

  static override from(raw: Physics2DDistanceJointRaw): Physics2DDistanceJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DDistanceJoint
        ? (new Class(raw) as Physics2DDistanceJoint)
        : new Physics2DDistanceJoint(raw);
    }
    if (wrapper instanceof Physics2DDistanceJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DDistanceJoint: the entity already has a different wrapper');
  }

  get dampingRatio(): number {
    return this.raw.dampingRatio;
  }

  set dampingRatio(value: number) {
    this.raw.dampingRatio = value;
  }

  get frequencyHz(): number {
    return this.raw.frequencyHz;
  }

  set frequencyHz(value: number) {
    this.raw.frequencyHz = value;
  }

  get length(): number {
    return this.raw.length;
  }

  set length(value: number) {
    this.raw.length = value;
  }
}
