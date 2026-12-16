import type {
  Physics2DRopeJoint as Physics2DRopeJointRaw,
  Physics2DRopeJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DRopeJointKind, createPhysics2DRopeJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DRopeJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DRopeJointKind, Physics2DRopeJoint);
  }

  declare readonly raw: Physics2DRopeJointRaw;

  constructor(raw: Physics2DRopeJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DRopeJointOptions>): Physics2DRopeJoint {
    return new Physics2DRopeJoint(createPhysics2DRopeJoint(options));
  }

  static override from(raw: Physics2DRopeJointRaw): Physics2DRopeJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DRopeJoint
        ? (new Class(raw) as Physics2DRopeJoint)
        : new Physics2DRopeJoint(raw);
    }
    if (wrapper instanceof Physics2DRopeJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DRopeJoint: the entity already has a different wrapper');
  }

  get maxLength(): number {
    return this.raw.maxLength;
  }

  set maxLength(value: number) {
    this.raw.maxLength = value;
  }
}
