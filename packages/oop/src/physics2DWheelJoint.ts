import type {
  Physics2DWheelJoint as Physics2DWheelJointRaw,
  Physics2DWheelJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DWheelJointKind, createPhysics2DWheelJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DWheelJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DWheelJointKind, Physics2DWheelJoint);
  }

  declare readonly raw: Physics2DWheelJointRaw;

  constructor(raw: Physics2DWheelJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DWheelJointOptions>): Physics2DWheelJoint {
    return new Physics2DWheelJoint(createPhysics2DWheelJoint(options));
  }

  static override from(raw: Physics2DWheelJointRaw): Physics2DWheelJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DWheelJoint
        ? (new Class(raw) as Physics2DWheelJoint)
        : new Physics2DWheelJoint(raw);
    }
    if (wrapper instanceof Physics2DWheelJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DWheelJoint: the entity already has a different wrapper');
  }

  get dampingRatio(): number {
    return this.raw.dampingRatio;
  }

  set dampingRatio(value: number) {
    this.raw.dampingRatio = value;
  }

  get enableMotor(): boolean {
    return this.raw.enableMotor;
  }

  set enableMotor(value: boolean) {
    this.raw.enableMotor = value;
  }

  get frequencyHz(): number {
    return this.raw.frequencyHz;
  }

  set frequencyHz(value: number) {
    this.raw.frequencyHz = value;
  }

  get localAxisAX(): number {
    return this.raw.localAxisAX;
  }

  set localAxisAX(value: number) {
    this.raw.localAxisAX = value;
  }

  get localAxisAY(): number {
    return this.raw.localAxisAY;
  }

  set localAxisAY(value: number) {
    this.raw.localAxisAY = value;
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

  get restTranslation(): number {
    return this.raw.restTranslation;
  }

  set restTranslation(value: number) {
    this.raw.restTranslation = value;
  }
}
