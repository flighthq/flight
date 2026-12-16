import type {
  Physics3DJoint as Physics3DJointRaw,
  Physics3DJointReaction as Physics3DJointReactionRaw,
  Physics3DWorld as Physics3DWorldRaw,
} from '@flighthq/physics3d/contract';
import {
  clearPhysics3DJointReaction,
  createPhysics3DJointReaction,
  getPhysics3DJointReactionForce,
  getPhysics3DJointReactionTorque,
  writePhysics3DJointReaction,
} from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DJoint } from './physics3DJoint.ts';
import type { Physics3DWorld } from './physics3DWorld.ts';

export class Physics3DJointReaction extends Entity {
  declare readonly raw: Physics3DJointReactionRaw;

  constructor(raw: Physics3DJointReactionRaw = createPhysics3DJointReaction()) {
    super(raw);
  }

  static create(): Physics3DJointReaction {
    return new Physics3DJointReaction(createPhysics3DJointReaction());
  }

  static override from(raw: Physics3DJointReactionRaw): Physics3DJointReaction {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DJointReaction(raw);
    if (wrapper instanceof Physics3DJointReaction) return wrapper;
    throw new TypeError('Cannot create Physics3DJointReaction: the entity already has a different wrapper');
  }

  get force(): number {
    return getPhysics3DJointReactionForce(this.raw);
  }

  get forceX(): number {
    return this.raw.forceX;
  }

  set forceX(value: number) {
    this.raw.forceX = value;
  }

  get forceY(): number {
    return this.raw.forceY;
  }

  set forceY(value: number) {
    this.raw.forceY = value;
  }

  get forceZ(): number {
    return this.raw.forceZ;
  }

  set forceZ(value: number) {
    this.raw.forceZ = value;
  }

  get torque(): number {
    return getPhysics3DJointReactionTorque(this.raw);
  }

  get torqueX(): number {
    return this.raw.torqueX;
  }

  set torqueX(value: number) {
    this.raw.torqueX = value;
  }

  get torqueY(): number {
    return this.raw.torqueY;
  }

  set torqueY(value: number) {
    this.raw.torqueY = value;
  }

  get torqueZ(): number {
    return this.raw.torqueZ;
  }

  set torqueZ(value: number) {
    this.raw.torqueZ = value;
  }

  clear(): this {
    clearPhysics3DJointReaction(this.raw);
    return this;
  }

  write(
    world: Physics3DWorld | Readonly<Physics3DWorldRaw>,
    joint: Physics3DJoint | Readonly<Physics3DJointRaw>,
    dt: number,
  ): boolean {
    return writePhysics3DJointReaction(
      world instanceof Entity ? world.raw : world,
      joint instanceof Entity ? joint.raw : joint,
      dt,
      this.raw,
    );
  }
}
