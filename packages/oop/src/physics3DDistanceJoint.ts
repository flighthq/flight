import type {
  Physics3DDistanceJoint as Physics3DDistanceJointRaw,
  Physics3DDistanceJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DDistanceJointKind, createPhysics3DDistanceJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DDistanceJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DDistanceJointKind, Physics3DDistanceJoint);
  }

  declare readonly raw: Physics3DDistanceJointRaw;

  constructor(raw: Physics3DDistanceJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DDistanceJointOptions>): Physics3DDistanceJoint {
    return new Physics3DDistanceJoint(createPhysics3DDistanceJoint(options));
  }

  static override from(raw: Physics3DDistanceJointRaw): Physics3DDistanceJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DDistanceJoint
        ? (new Class(raw) as Physics3DDistanceJoint)
        : new Physics3DDistanceJoint(raw);
    }
    if (wrapper instanceof Physics3DDistanceJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DDistanceJoint: the entity already has a different wrapper');
  }

  get dampingRatio(): number {
    return this.raw.dampingRatio;
  }

  set dampingRatio(value: number) {
    this.raw.dampingRatio = value;
  }

  get enableLimit(): boolean {
    return this.raw.enableLimit;
  }

  set enableLimit(value: boolean) {
    this.raw.enableLimit = value;
  }

  get enableSpring(): boolean {
    return this.raw.enableSpring;
  }

  set enableSpring(value: boolean) {
    this.raw.enableSpring = value;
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

  get lowerLimitImpulse(): number {
    return this.raw.lowerLimitImpulse;
  }

  set lowerLimitImpulse(value: number) {
    this.raw.lowerLimitImpulse = value;
  }

  get maxLength(): number {
    return this.raw.maxLength;
  }

  set maxLength(value: number) {
    this.raw.maxLength = value;
  }

  get minLength(): number {
    return this.raw.minLength;
  }

  set minLength(value: number) {
    this.raw.minLength = value;
  }

  get upperLimitImpulse(): number {
    return this.raw.upperLimitImpulse;
  }

  set upperLimitImpulse(value: number) {
    this.raw.upperLimitImpulse = value;
  }
}
