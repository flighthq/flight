import type {
  Physics3DBallAndSocketJoint as Physics3DBallAndSocketJointRaw,
  Physics3DBallAndSocketJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DBallAndSocketJointKind, createPhysics3DBallAndSocketJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DBallAndSocketJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DBallAndSocketJointKind, Physics3DBallAndSocketJoint);
  }

  declare readonly raw: Physics3DBallAndSocketJointRaw;

  constructor(raw: Physics3DBallAndSocketJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DBallAndSocketJointOptions>): Physics3DBallAndSocketJoint {
    return new Physics3DBallAndSocketJoint(createPhysics3DBallAndSocketJoint(options));
  }

  static override from(raw: Physics3DBallAndSocketJointRaw): Physics3DBallAndSocketJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DBallAndSocketJoint
        ? (new Class(raw) as Physics3DBallAndSocketJoint)
        : new Physics3DBallAndSocketJoint(raw);
    }
    if (wrapper instanceof Physics3DBallAndSocketJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DBallAndSocketJoint: the entity already has a different wrapper');
  }
}
