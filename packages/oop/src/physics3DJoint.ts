import type {
  Physics3DJoint as Physics3DJointRaw,
  Physics3DJointKind,
  Physics3DJointReaction as Physics3DJointReactionRaw,
  Physics3DWorld as Physics3DWorldRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';
import {
  accumulatePhysics3DJointRowReaction,
  breakPhysics3DJoint,
  invalidatePhysics3DJoint,
  isPhysics3DJointBreakable,
  removePhysics3DJoint,
  writePhysics3DJointAnchorVelocity,
  writePhysics3DJointAnchors,
  writePhysics3DJointSeparation,
} from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { getEntityClass } from './entityClasses.ts';
import type { Physics3DJointReaction } from './physics3DJointReaction.ts';
import type { Physics3DWorld } from './physics3DWorld.ts';
import type { RigidBody3D } from './rigidBody3D.ts';

export class Physics3DJoint extends Entity {
  declare readonly raw: Physics3DJointRaw;

  constructor(raw: Physics3DJointRaw) {
    super(raw);
  }

  static override from(raw: Physics3DJointRaw): Physics3DJoint {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) {
      const Class = getEntityClass(raw.kind);
      return Class !== null && Class.prototype instanceof Physics3DJoint
        ? (new Class(raw) as Physics3DJoint)
        : new Physics3DJoint(raw);
    }
    if (wrapper instanceof Physics3DJoint) return wrapper;
    throw new TypeError('Cannot create Physics3DJoint: the entity already has a different wrapper');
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

  get broken(): boolean {
    return this.raw.broken;
  }

  set broken(value: boolean) {
    this.raw.broken = value;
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

  get impulse3(): number {
    return this.raw.impulse3;
  }

  set impulse3(value: number) {
    this.raw.impulse3 = value;
  }

  get impulse4(): number {
    return this.raw.impulse4;
  }

  set impulse4(value: number) {
    this.raw.impulse4 = value;
  }

  get impulse5(): number {
    return this.raw.impulse5;
  }

  set impulse5(value: number) {
    this.raw.impulse5 = value;
  }

  get kind(): Physics3DJointKind {
    return this.raw.kind;
  }

  set kind(value: Physics3DJointKind) {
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

  get localAnchorAZ(): number {
    return this.raw.localAnchorAZ;
  }

  set localAnchorAZ(value: number) {
    this.raw.localAnchorAZ = value;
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

  get localAnchorBZ(): number {
    return this.raw.localAnchorBZ;
  }

  set localAnchorBZ(value: number) {
    this.raw.localAnchorBZ = value;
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

  get rAZ(): number {
    return this.raw.rAZ;
  }

  set rAZ(value: number) {
    this.raw.rAZ = value;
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

  get rBZ(): number {
    return this.raw.rBZ;
  }

  set rBZ(value: number) {
    this.raw.rBZ = value;
  }

  accumulateRowReaction(
    state: readonly number[],
    offset: number,
    impulse: number,
    out: Physics3DJointReaction | Physics3DJointReactionRaw,
  ): void {
    accumulatePhysics3DJointRowReaction(this.raw, state, offset, impulse, out instanceof Entity ? out.raw : out);
  }

  break(world: Physics3DWorld | Physics3DWorldRaw): void {
    breakPhysics3DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }

  invalidate(world: Physics3DWorld | Physics3DWorldRaw): boolean {
    return invalidatePhysics3DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }

  isBreakable(): boolean {
    return isPhysics3DJointBreakable(this.raw);
  }

  remove(world: Physics3DWorld | Physics3DWorldRaw): boolean {
    return removePhysics3DJoint(world instanceof Entity ? world.raw : world, this.raw);
  }

  writeAnchors(bodyA: RigidBody3D | Readonly<RigidBody3DRaw>, bodyB: RigidBody3D | Readonly<RigidBody3DRaw>): void {
    writePhysics3DJointAnchors(
      bodyA instanceof Entity ? bodyA.raw : bodyA,
      bodyB instanceof Entity ? bodyB.raw : bodyB,
      this.raw,
    );
  }

  writeAnchorVelocity(
    bodyA: RigidBody3D | Readonly<RigidBody3DRaw>,
    bodyB: RigidBody3D | Readonly<RigidBody3DRaw>,
    out: number[],
  ): void {
    writePhysics3DJointAnchorVelocity(
      bodyA instanceof Entity ? bodyA.raw : bodyA,
      bodyB instanceof Entity ? bodyB.raw : bodyB,
      this.raw,
      out,
    );
  }

  writeSeparation(
    bodyA: RigidBody3D | Readonly<RigidBody3DRaw>,
    bodyB: RigidBody3D | Readonly<RigidBody3DRaw>,
    out: number[],
  ): void {
    writePhysics3DJointSeparation(
      bodyA instanceof Entity ? bodyA.raw : bodyA,
      bodyB instanceof Entity ? bodyB.raw : bodyB,
      this.raw,
      out,
    );
  }
}
