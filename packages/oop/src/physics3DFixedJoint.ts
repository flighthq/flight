import type {
  Physics3DFixedJoint as Physics3DFixedJointRaw,
  Physics3DFixedJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DFixedJointKind, createPhysics3DFixedJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DFixedJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DFixedJointKind, Physics3DFixedJoint);
  }

  declare readonly raw: Physics3DFixedJointRaw;

  constructor(raw: Physics3DFixedJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DFixedJointOptions>): Physics3DFixedJoint {
    return new Physics3DFixedJoint(createPhysics3DFixedJoint(options));
  }

  static override from(raw: Physics3DFixedJointRaw): Physics3DFixedJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DFixedJoint
        ? (new Class(raw) as Physics3DFixedJoint)
        : new Physics3DFixedJoint(raw);
    }
    if (wrapper instanceof Physics3DFixedJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DFixedJoint: the entity already has a different wrapper');
  }

  get localRotationAW(): number {
    return this.raw.localRotationAW;
  }

  set localRotationAW(value: number) {
    this.raw.localRotationAW = value;
  }

  get localRotationAX(): number {
    return this.raw.localRotationAX;
  }

  set localRotationAX(value: number) {
    this.raw.localRotationAX = value;
  }

  get localRotationAY(): number {
    return this.raw.localRotationAY;
  }

  set localRotationAY(value: number) {
    this.raw.localRotationAY = value;
  }

  get localRotationAZ(): number {
    return this.raw.localRotationAZ;
  }

  set localRotationAZ(value: number) {
    this.raw.localRotationAZ = value;
  }

  get localRotationBW(): number {
    return this.raw.localRotationBW;
  }

  set localRotationBW(value: number) {
    this.raw.localRotationBW = value;
  }

  get localRotationBX(): number {
    return this.raw.localRotationBX;
  }

  set localRotationBX(value: number) {
    this.raw.localRotationBX = value;
  }

  get localRotationBY(): number {
    return this.raw.localRotationBY;
  }

  set localRotationBY(value: number) {
    this.raw.localRotationBY = value;
  }

  get localRotationBZ(): number {
    return this.raw.localRotationBZ;
  }

  set localRotationBZ(value: number) {
    this.raw.localRotationBZ = value;
  }
}
