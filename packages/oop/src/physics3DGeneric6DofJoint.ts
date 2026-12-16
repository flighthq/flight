import type {
  Physics3DGeneric6DofJoint as Physics3DGeneric6DofJointRaw,
  Physics3DGeneric6DofJointOptions,
} from '@flighthq/physics3d/contract';
import { Physics3DGeneric6DofJointKind, createPhysics3DGeneric6DofJoint } from '@flighthq/physics3d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics3DJoint } from './physics3DJoint.ts';

export class Physics3DGeneric6DofJoint extends Physics3DJoint {
  static {
    registerEntityClass(Physics3DGeneric6DofJointKind, Physics3DGeneric6DofJoint);
  }

  declare readonly raw: Physics3DGeneric6DofJointRaw;

  constructor(raw: Physics3DGeneric6DofJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics3DGeneric6DofJointOptions>): Physics3DGeneric6DofJoint {
    return new Physics3DGeneric6DofJoint(createPhysics3DGeneric6DofJoint(options));
  }

  static override from(raw: Physics3DGeneric6DofJointRaw): Physics3DGeneric6DofJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DGeneric6DofJoint
        ? (new Class(raw) as Physics3DGeneric6DofJoint)
        : new Physics3DGeneric6DofJoint(raw);
    }
    if (wrapper instanceof Physics3DGeneric6DofJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DGeneric6DofJoint: the entity already has a different wrapper');
  }

  get enableLimitSpring(): boolean {
    return this.raw.enableLimitSpring;
  }

  set enableLimitSpring(value: boolean) {
    this.raw.enableLimitSpring = value;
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

  get lowerAngularX(): number {
    return this.raw.lowerAngularX;
  }

  set lowerAngularX(value: number) {
    this.raw.lowerAngularX = value;
  }

  get lowerAngularY(): number {
    return this.raw.lowerAngularY;
  }

  set lowerAngularY(value: number) {
    this.raw.lowerAngularY = value;
  }

  get lowerAngularZ(): number {
    return this.raw.lowerAngularZ;
  }

  set lowerAngularZ(value: number) {
    this.raw.lowerAngularZ = value;
  }

  get lowerLimitImpulses(): number[] {
    return this.raw.lowerLimitImpulses;
  }

  set lowerLimitImpulses(value: number[]) {
    this.raw.lowerLimitImpulses = value;
  }

  get lowerLinearX(): number {
    return this.raw.lowerLinearX;
  }

  set lowerLinearX(value: number) {
    this.raw.lowerLinearX = value;
  }

  get lowerLinearY(): number {
    return this.raw.lowerLinearY;
  }

  set lowerLinearY(value: number) {
    this.raw.lowerLinearY = value;
  }

  get lowerLinearZ(): number {
    return this.raw.lowerLinearZ;
  }

  set lowerLinearZ(value: number) {
    this.raw.lowerLinearZ = value;
  }

  get upperAngularX(): number {
    return this.raw.upperAngularX;
  }

  set upperAngularX(value: number) {
    this.raw.upperAngularX = value;
  }

  get upperAngularY(): number {
    return this.raw.upperAngularY;
  }

  set upperAngularY(value: number) {
    this.raw.upperAngularY = value;
  }

  get upperAngularZ(): number {
    return this.raw.upperAngularZ;
  }

  set upperAngularZ(value: number) {
    this.raw.upperAngularZ = value;
  }

  get upperLimitImpulses(): number[] {
    return this.raw.upperLimitImpulses;
  }

  set upperLimitImpulses(value: number[]) {
    this.raw.upperLimitImpulses = value;
  }

  get upperLinearX(): number {
    return this.raw.upperLinearX;
  }

  set upperLinearX(value: number) {
    this.raw.upperLinearX = value;
  }

  get upperLinearY(): number {
    return this.raw.upperLinearY;
  }

  set upperLinearY(value: number) {
    this.raw.upperLinearY = value;
  }

  get upperLinearZ(): number {
    return this.raw.upperLinearZ;
  }

  set upperLinearZ(value: number) {
    this.raw.upperLinearZ = value;
  }
}
