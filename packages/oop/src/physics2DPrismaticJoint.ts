import type {
  Physics2DPrismaticJoint as Physics2DPrismaticJointRaw,
  Physics2DPrismaticJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DPrismaticJointKind, createPhysics2DPrismaticJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DPrismaticJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DPrismaticJointKind, Physics2DPrismaticJoint);
  }

  declare readonly raw: Physics2DPrismaticJointRaw;

  constructor(raw: Physics2DPrismaticJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DPrismaticJointOptions>): Physics2DPrismaticJoint {
    return new Physics2DPrismaticJoint(createPhysics2DPrismaticJoint(options));
  }

  static override from(raw: Physics2DPrismaticJointRaw): Physics2DPrismaticJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DPrismaticJoint
        ? (new Class(raw) as Physics2DPrismaticJoint)
        : new Physics2DPrismaticJoint(raw);
    }
    if (wrapper instanceof Physics2DPrismaticJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DPrismaticJoint: the entity already has a different wrapper');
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

  get lowerTranslation(): number {
    return this.raw.lowerTranslation;
  }

  set lowerTranslation(value: number) {
    this.raw.lowerTranslation = value;
  }

  get maxMotorForce(): number {
    return this.raw.maxMotorForce;
  }

  set maxMotorForce(value: number) {
    this.raw.maxMotorForce = value;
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

  get upperTranslation(): number {
    return this.raw.upperTranslation;
  }

  set upperTranslation(value: number) {
    this.raw.upperTranslation = value;
  }
}
