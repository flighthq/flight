import type {
  Physics2DMouseJoint as Physics2DMouseJointRaw,
  Physics2DMouseJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DMouseJointKind, createPhysics2DMouseJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DMouseJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DMouseJointKind, Physics2DMouseJoint);
  }

  declare readonly raw: Physics2DMouseJointRaw;

  constructor(raw: Physics2DMouseJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DMouseJointOptions>): Physics2DMouseJoint {
    return new Physics2DMouseJoint(createPhysics2DMouseJoint(options));
  }

  static override from(raw: Physics2DMouseJointRaw): Physics2DMouseJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DMouseJoint
        ? (new Class(raw) as Physics2DMouseJoint)
        : new Physics2DMouseJoint(raw);
    }
    if (wrapper instanceof Physics2DMouseJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DMouseJoint: the entity already has a different wrapper');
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

  get maxForce(): number {
    return this.raw.maxForce;
  }

  set maxForce(value: number) {
    this.raw.maxForce = value;
  }

  get targetX(): number {
    return this.raw.targetX;
  }

  set targetX(value: number) {
    this.raw.targetX = value;
  }

  get targetY(): number {
    return this.raw.targetY;
  }

  set targetY(value: number) {
    this.raw.targetY = value;
  }
}
