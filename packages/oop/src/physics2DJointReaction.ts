import type {
  Physics2DJoint as Physics2DJointRaw,
  Physics2DJointReaction as Physics2DJointReactionRaw,
  Physics2DWorld as Physics2DWorldRaw,
} from '@flighthq/physics2d/contract';
import { createPhysics2DJointReaction, writePhysics2DJointReaction } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DJoint } from './physics2DJoint.ts';
import type { Physics2DWorld } from './physics2DWorld.ts';

export class Physics2DJointReaction extends Entity {
  declare readonly raw: Physics2DJointReactionRaw;

  constructor(raw: Physics2DJointReactionRaw = createPhysics2DJointReaction()) {
    super(raw);
  }

  static create(): Physics2DJointReaction {
    return new Physics2DJointReaction(createPhysics2DJointReaction());
  }

  static override from(raw: Physics2DJointReactionRaw): Physics2DJointReaction {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DJointReaction(raw);
    if (wrapper instanceof Physics2DJointReaction) return wrapper;
    throw new TypeError('Cannot create Physics2DJointReaction: the entity already has a different wrapper');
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

  get torque(): number {
    return this.raw.torque;
  }

  set torque(value: number) {
    this.raw.torque = value;
  }

  write(
    world: Physics2DWorld | Readonly<Physics2DWorldRaw>,
    joint: Physics2DJoint | Readonly<Physics2DJointRaw>,
    dt: number,
  ): boolean {
    return writePhysics2DJointReaction(
      world instanceof Entity ? world.raw : world,
      joint instanceof Entity ? joint.raw : joint,
      dt,
      this.raw,
    );
  }
}
