import type {
  Physics3DConeTwistJoint as Physics3DConeTwistJointRaw,
  Physics3DConeTwistJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DConeTwistJointKind, createPhysics3DConeTwistJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DConeTwistJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DConeTwistJointKind, Physics3DConeTwistJoint);
  }

  declare readonly raw: Physics3DConeTwistJointRaw;

  constructor(raw: Physics3DConeTwistJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DConeTwistJointOptions>): Physics3DConeTwistJoint {
    return new Physics3DConeTwistJoint(createPhysics3DConeTwistJoint(options));
  }

  static override from(raw: Physics3DConeTwistJointRaw): Physics3DConeTwistJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DConeTwistJoint
        ? (new Class(raw) as Physics3DConeTwistJoint)
        : new Physics3DConeTwistJoint(raw);
    }
    if (wrapper instanceof Physics3DConeTwistJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DConeTwistJoint: the entity already has a different wrapper');
  }

  get enableLimitSpring(): boolean {
    return this.raw.enableLimitSpring;
  }

  set enableLimitSpring(value: boolean) {
    this.raw.enableLimitSpring = value;
  }

  get enableSwingLimit(): boolean {
    return this.raw.enableSwingLimit;
  }

  set enableSwingLimit(value: boolean) {
    this.raw.enableSwingLimit = value;
  }

  get enableTwistLimit(): boolean {
    return this.raw.enableTwistLimit;
  }

  set enableTwistLimit(value: boolean) {
    this.raw.enableTwistLimit = value;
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

  get lowerTwistAngle(): number {
    return this.raw.lowerTwistAngle;
  }

  set lowerTwistAngle(value: number) {
    this.raw.lowerTwistAngle = value;
  }

  get lowerTwistImpulse(): number {
    return this.raw.lowerTwistImpulse;
  }

  set lowerTwistImpulse(value: number) {
    this.raw.lowerTwistImpulse = value;
  }

  get swingLimitImpulse(): number {
    return this.raw.swingLimitImpulse;
  }

  set swingLimitImpulse(value: number) {
    this.raw.swingLimitImpulse = value;
  }

  get swingLimitY(): number {
    return this.raw.swingLimitY;
  }

  set swingLimitY(value: number) {
    this.raw.swingLimitY = value;
  }

  get swingLimitZ(): number {
    return this.raw.swingLimitZ;
  }

  set swingLimitZ(value: number) {
    this.raw.swingLimitZ = value;
  }

  get upperTwistAngle(): number {
    return this.raw.upperTwistAngle;
  }

  set upperTwistAngle(value: number) {
    this.raw.upperTwistAngle = value;
  }

  get upperTwistImpulse(): number {
    return this.raw.upperTwistImpulse;
  }

  set upperTwistImpulse(value: number) {
    this.raw.upperTwistImpulse = value;
  }
}
