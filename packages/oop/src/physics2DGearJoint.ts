import type {
  Physics2DGearCoordinateKind,
  Physics2DGearJoint as Physics2DGearJointRaw,
  Physics2DGearJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DGearJointKind, createPhysics2DGearJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DGearJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DGearJointKind, Physics2DGearJoint);
  }

  declare readonly raw: Physics2DGearJointRaw;

  constructor(raw: Physics2DGearJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DGearJointOptions>): Physics2DGearJoint {
    return new Physics2DGearJoint(createPhysics2DGearJoint(options));
  }

  static override from(raw: Physics2DGearJointRaw): Physics2DGearJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DGearJoint
        ? (new Class(raw) as Physics2DGearJoint)
        : new Physics2DGearJoint(raw);
    }
    if (wrapper instanceof Physics2DGearJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DGearJoint: the entity already has a different wrapper');
  }

  get axisAX(): number {
    return this.raw.axisAX;
  }

  set axisAX(value: number) {
    this.raw.axisAX = value;
  }

  get axisAY(): number {
    return this.raw.axisAY;
  }

  set axisAY(value: number) {
    this.raw.axisAY = value;
  }

  get axisBX(): number {
    return this.raw.axisBX;
  }

  set axisBX(value: number) {
    this.raw.axisBX = value;
  }

  get axisBY(): number {
    return this.raw.axisBY;
  }

  set axisBY(value: number) {
    this.raw.axisBY = value;
  }

  get constant(): number {
    return this.raw.constant;
  }

  set constant(value: number) {
    this.raw.constant = value;
  }

  get coordinateA(): Physics2DGearCoordinateKind {
    return this.raw.coordinateA;
  }

  set coordinateA(value: Physics2DGearCoordinateKind) {
    this.raw.coordinateA = value;
  }

  get coordinateB(): Physics2DGearCoordinateKind {
    return this.raw.coordinateB;
  }

  set coordinateB(value: Physics2DGearCoordinateKind) {
    this.raw.coordinateB = value;
  }

  get ratio(): number {
    return this.raw.ratio;
  }

  set ratio(value: number) {
    this.raw.ratio = value;
  }
}
