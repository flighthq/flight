import type {
  Physics2DRevoluteJoint as Physics2DRevoluteJointRaw,
  Physics2DRevoluteJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DRevoluteJointKind, createPhysics2DRevoluteJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DRevoluteJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DRevoluteJointKind, Physics2DRevoluteJoint);
  }

  declare readonly raw: Physics2DRevoluteJointRaw;

  constructor(raw: Physics2DRevoluteJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DRevoluteJointOptions>): Physics2DRevoluteJoint {
    return new Physics2DRevoluteJoint(createPhysics2DRevoluteJoint(options));
  }

  static override from(raw: Physics2DRevoluteJointRaw): Physics2DRevoluteJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DRevoluteJoint
        ? (new Class(raw) as Physics2DRevoluteJoint)
        : new Physics2DRevoluteJoint(raw);
    }
    if (wrapper instanceof Physics2DRevoluteJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DRevoluteJoint: the entity already has a different wrapper');
  }

  get enableLimit(): boolean {
    return this.raw.enableLimit;
  }

  set enableLimit(value: boolean) {
    this.raw.enableLimit = value;
  }

  get enableLimitSpring(): boolean {
    return this.raw.enableLimitSpring;
  }

  set enableLimitSpring(value: boolean) {
    this.raw.enableLimitSpring = value;
  }

  get enableMotor(): boolean {
    return this.raw.enableMotor;
  }

  set enableMotor(value: boolean) {
    this.raw.enableMotor = value;
  }

  get limitDampingRatio(): number {
    return this.raw.limitDampingRatio;
  }

  set limitDampingRatio(value: number) {
    this.raw.limitDampingRatio = value;
  }

  get limitFrequencyHz(): number {
    return this.raw.limitFrequencyHz;
  }

  set limitFrequencyHz(value: number) {
    this.raw.limitFrequencyHz = value;
  }

  get lowerAngle(): number {
    return this.raw.lowerAngle;
  }

  set lowerAngle(value: number) {
    this.raw.lowerAngle = value;
  }

  get maxMotorTorque(): number {
    return this.raw.maxMotorTorque;
  }

  set maxMotorTorque(value: number) {
    this.raw.maxMotorTorque = value;
  }

  get motorImpulse(): number {
    return this.raw.motorImpulse;
  }

  set motorImpulse(value: number) {
    this.raw.motorImpulse = value;
  }

  get motorSpeed(): number {
    return this.raw.motorSpeed;
  }

  set motorSpeed(value: number) {
    this.raw.motorSpeed = value;
  }

  get referenceAngle(): number {
    return this.raw.referenceAngle;
  }

  set referenceAngle(value: number) {
    this.raw.referenceAngle = value;
  }

  get upperAngle(): number {
    return this.raw.upperAngle;
  }

  set upperAngle(value: number) {
    this.raw.upperAngle = value;
  }
}
