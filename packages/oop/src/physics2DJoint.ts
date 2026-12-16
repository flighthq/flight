import type {
  Physics2DJoint as Physics2DJointRaw,
  Physics2DJointKind,
  Physics2DWorld as Physics2DWorldRaw,
} from '@flighthq/physics2d/contract';
import { addPhysics2DJoint, invalidatePhysics2DJoint, removePhysics2DJoint } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import type { Physics2DWorld } from './physics2DWorld.ts';

export class Physics2DJoint extends Entity {
  declare readonly raw: Physics2DJointRaw;

  constructor(raw: Physics2DJointRaw) {
    super(raw);
  }

  static override from(raw: Physics2DJointRaw): Physics2DJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics2DJoint
        ? (new Class(raw) as Physics2DJoint)
        : new Physics2DJoint(raw);
    }
    if (wrapper instanceof Physics2DJoint) return wrapper;
    throw new TypeError('Cannot create Physics2DJoint: the entity already has a different wrapper');
  }

  get bodyA(): number {
    return this.raw.bodyA;
  }

  set bodyA(value: number) {
    this.raw.bodyA = value;
  }

  get bodyB(): number {
    return this.raw.bodyB;
  }

  set bodyB(value: number) {
    this.raw.bodyB = value;
  }

  get breakForce(): number {
    return this.raw.breakForce;
  }

  set breakForce(value: number) {
    this.raw.breakForce = value;
  }

  get breakTorque(): number {
    return this.raw.breakTorque;
  }

  set breakTorque(value: number) {
    this.raw.breakTorque = value;
  }

  get collideConnected(): boolean {
    return this.raw.collideConnected;
  }

  set collideConnected(value: boolean) {
    this.raw.collideConnected = value;
  }

  get impulse0(): number {
    return this.raw.impulse0;
  }

  set impulse0(value: number) {
    this.raw.impulse0 = value;
  }

  get impulse1(): number {
    return this.raw.impulse1;
  }

  set impulse1(value: number) {
    this.raw.impulse1 = value;
  }

  get impulse2(): number {
    return this.raw.impulse2;
  }

  set impulse2(value: number) {
    this.raw.impulse2 = value;
  }

  get kind(): Physics2DJointKind {
    return this.raw.kind;
  }

  set kind(value: Physics2DJointKind) {
    this.raw.kind = value;
  }

  get localAnchorAX(): number {
    return this.raw.localAnchorAX;
  }

  set localAnchorAX(value: number) {
    this.raw.localAnchorAX = value;
  }

  get localAnchorAY(): number {
    return this.raw.localAnchorAY;
  }

  set localAnchorAY(value: number) {
    this.raw.localAnchorAY = value;
  }

  get localAnchorBX(): number {
    return this.raw.localAnchorBX;
  }

  set localAnchorBX(value: number) {
    this.raw.localAnchorBX = value;
  }

  get localAnchorBY(): number {
    return this.raw.localAnchorBY;
  }

  set localAnchorBY(value: number) {
    this.raw.localAnchorBY = value;
  }

  get rAX(): number {
    return this.raw.rAX;
  }

  set rAX(value: number) {
    this.raw.rAX = value;
  }

  get rAY(): number {
    return this.raw.rAY;
  }

  set rAY(value: number) {
    this.raw.rAY = value;
  }

  get rBX(): number {
    return this.raw.rBX;
  }

  set rBX(value: number) {
    this.raw.rBX = value;
  }

  get rBY(): number {
    return this.raw.rBY;
  }

  set rBY(value: number) {
    this.raw.rBY = value;
  }

  add(world: Physics2DWorld | Physics2DWorldRaw): void {
    addPhysics2DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }

  invalidate(world: Physics2DWorld | Physics2DWorldRaw): boolean {
    return invalidatePhysics2DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }

  remove(world: Physics2DWorld | Physics2DWorldRaw): boolean {
    return removePhysics2DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }
}
