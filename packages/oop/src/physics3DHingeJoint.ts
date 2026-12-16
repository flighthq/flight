import type {
  Physics3DHingeJoint as Physics3DHingeJointRaw,
  Physics3DHingeJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DHingeJointKind, createPhysics3DHingeJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DHingeJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DHingeJointKind, Physics3DHingeJoint);
  }

  declare readonly raw: Physics3DHingeJointRaw;

  constructor(raw: Physics3DHingeJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DHingeJointOptions>): Physics3DHingeJoint {
    return new Physics3DHingeJoint(createPhysics3DHingeJoint(options));
  }

  static override from(raw: Physics3DHingeJointRaw): Physics3DHingeJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DHingeJoint
        ? (new Class(raw) as Physics3DHingeJoint)
        : new Physics3DHingeJoint(raw);
    }
    if (wrapper instanceof Physics3DHingeJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DHingeJoint: the entity already has a different wrapper');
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

  get lowerAngle(): number {
    return this.raw.lowerAngle;
  }

  set lowerAngle(value: number) {
    this.raw.lowerAngle = value;
  }

  get lowerLimitImpulse(): number {
    return this.raw.lowerLimitImpulse;
  }

  set lowerLimitImpulse(value: number) {
    this.raw.lowerLimitImpulse = value;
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

  get upperAngle(): number {
    return this.raw.upperAngle;
  }

  set upperAngle(value: number) {
    this.raw.upperAngle = value;
  }

  get upperLimitImpulse(): number {
    return this.raw.upperLimitImpulse;
  }

  set upperLimitImpulse(value: number) {
    this.raw.upperLimitImpulse = value;
  }
}
