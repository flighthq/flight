import type {
  Physics2DWeldJoint as Physics2DWeldJointRaw,
  Physics2DWeldJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DWeldJointKind, createPhysics2DWeldJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DWeldJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DWeldJointKind, Physics2DWeldJoint);
  }

  declare readonly raw: Physics2DWeldJointRaw;

  constructor(raw: Physics2DWeldJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DWeldJointOptions>): Physics2DWeldJoint {
    return new Physics2DWeldJoint(createPhysics2DWeldJoint(options));
  }

  static override from(raw: Physics2DWeldJointRaw): Physics2DWeldJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DWeldJoint
        ? (new Class(raw) as Physics2DWeldJoint)
        : new Physics2DWeldJoint(raw);
    }
    if (wrapper instanceof Physics2DWeldJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DWeldJoint: the entity already has a different wrapper');
  }

  get referenceAngle(): number {
    return this.raw.referenceAngle;
  }

  set referenceAngle(value: number) {
    this.raw.referenceAngle = value;
  }
}
