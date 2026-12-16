import type {
  Physics2DPulleyJoint as Physics2DPulleyJointRaw,
  Physics2DPulleyJointOptions,
} from '@flighthq/physics2d/contract';
import { Physics2DPulleyJointKind, createPhysics2DPulleyJoint } from '@flighthq/physics2d/contract';

import type { Entity } from './entity.ts';
import { getEntityWrapperAs } from './entity.ts';
import { getEntityClass, registerEntityClass } from './entityClasses.ts';
import { Physics2DJoint } from './physics2DJoint.ts';

export class Physics2DPulleyJoint extends Physics2DJoint {
  static {
    registerEntityClass(Physics2DPulleyJointKind, Physics2DPulleyJoint);
  }

  declare readonly raw: Physics2DPulleyJointRaw;

  constructor(raw: Physics2DPulleyJointRaw) {
    super(raw);
  }

  static create(options: Readonly<Physics2DPulleyJointOptions>): Physics2DPulleyJoint {
    return new Physics2DPulleyJoint(createPhysics2DPulleyJoint(options));
  }

  static override from(raw: Physics2DPulleyJointRaw): Physics2DPulleyJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DPulleyJoint
        ? (new Class(raw) as Physics2DPulleyJoint)
        : new Physics2DPulleyJoint(raw);
    }
    if (wrapper instanceof Physics2DPulleyJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DPulleyJoint: the entity already has a different wrapper');
  }

  get constant(): number {
    return this.raw.constant;
  }

  set constant(value: number) {
    this.raw.constant = value;
  }

  get groundAnchorAX(): number {
    return this.raw.groundAnchorAX;
  }

  set groundAnchorAX(value: number) {
    this.raw.groundAnchorAX = value;
  }

  get groundAnchorAY(): number {
    return this.raw.groundAnchorAY;
  }

  set groundAnchorAY(value: number) {
    this.raw.groundAnchorAY = value;
  }

  get groundAnchorBX(): number {
    return this.raw.groundAnchorBX;
  }

  set groundAnchorBX(value: number) {
    this.raw.groundAnchorBX = value;
  }

  get groundAnchorBY(): number {
    return this.raw.groundAnchorBY;
  }

  set groundAnchorBY(value: number) {
    this.raw.groundAnchorBY = value;
  }

  get ratio(): number {
    return this.raw.ratio;
  }

  set ratio(value: number) {
    this.raw.ratio = value;
  }
}
