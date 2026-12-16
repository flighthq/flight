import type { Physics3DJointFrames as Physics3DJointFramesRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DJointFrames, swapPhysics3DJointFrames } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DJointFrames extends Entity {
  declare readonly raw: Physics3DJointFramesRaw;

  constructor(raw: Physics3DJointFramesRaw = createPhysics3DJointFrames()) {
    super(raw);
  }

  static create(): Physics3DJointFrames {
    return new Physics3DJointFrames(createPhysics3DJointFrames());
  }

  static override from(raw: Physics3DJointFramesRaw): Physics3DJointFrames {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DJointFrames(raw);
    if (wrapper instanceof Physics3DJointFrames) return wrapper;
    throw new TypeError('Cannot create Physics3DJointFrames: the entity already has a different wrapper');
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

  swap(): void {
    swapPhysics3DJointFrames(this.raw);
  }
}
