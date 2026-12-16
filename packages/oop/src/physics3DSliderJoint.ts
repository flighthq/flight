import type {
  Physics3DSliderJoint as Physics3DSliderJointRaw,
  Physics3DSliderJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DSliderJointKind, createPhysics3DSliderJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DSliderJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DSliderJointKind, Physics3DSliderJoint);
  }

  declare readonly raw: Physics3DSliderJointRaw;

  constructor(raw: Physics3DSliderJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DSliderJointOptions>): Physics3DSliderJoint {
    return new Physics3DSliderJoint(createPhysics3DSliderJoint(options));
  }

  static override from(raw: Physics3DSliderJointRaw): Physics3DSliderJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DSliderJoint
        ? (new Class(raw) as Physics3DSliderJoint)
        : new Physics3DSliderJoint(raw);
    }
    if (wrapper instanceof Physics3DSliderJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DSliderJoint: the entity already has a different wrapper');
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

  get lowerLimitImpulse(): number {
    return this.raw.lowerLimitImpulse;
  }

  set lowerLimitImpulse(value: number) {
    this.raw.lowerLimitImpulse = value;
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

  get upperLimitImpulse(): number {
    return this.raw.upperLimitImpulse;
  }

  set upperLimitImpulse(value: number) {
    this.raw.upperLimitImpulse = value;
  }

  get upperTranslation(): number {
    return this.raw.upperTranslation;
  }

  set upperTranslation(value: number) {
    this.raw.upperTranslation = value;
  }
}
