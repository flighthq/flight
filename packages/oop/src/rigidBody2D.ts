import type {
  Physics2DBodyType,
  Physics2DCollider as Physics2DColliderRaw,
  RigidBody2D as RigidBody2DRaw,
} from '@flighthq/physics2d/contract';
import { createRigidBody2D, isRigidBody2DPairAwake, updateRigidBody2DMassData } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class RigidBody2D extends Entity {
  declare readonly raw: RigidBody2DRaw;

  constructor(raw: RigidBody2DRaw) {
    super(raw);
  }

  static create(type: RigidBody2DRaw['type'], x: number, y: number, angle?: number): RigidBody2D {
    return new RigidBody2D(createRigidBody2D(type, x, y, angle));
  }

  static override from(raw: RigidBody2DRaw): RigidBody2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new RigidBody2D(raw);
    if (wrapper instanceof RigidBody2D) return wrapper;
    throw new TypeError('Cannot create RigidBody2D: the entity already has a different wrapper');
  }

  get angle(): number {
    return this.raw.angle;
  }

  set angle(value: number) {
    this.raw.angle = value;
  }

  get angularDamping(): number {
    return this.raw.angularDamping;
  }

  set angularDamping(value: number) {
    this.raw.angularDamping = value;
  }

  get angularVelocity(): number {
    return this.raw.angularVelocity;
  }

  set angularVelocity(value: number) {
    this.raw.angularVelocity = value;
  }

  get bullet(): boolean {
    return this.raw.bullet;
  }

  set bullet(value: boolean) {
    this.raw.bullet = value;
  }

  get centerX(): number {
    return this.raw.centerX;
  }

  set centerX(value: number) {
    this.raw.centerX = value;
  }

  get centerY(): number {
    return this.raw.centerY;
  }

  set centerY(value: number) {
    this.raw.centerY = value;
  }

  get colliders(): Physics2DColliderRaw[] {
    return this.raw.colliders;
  }

  set colliders(value: Physics2DColliderRaw[]) {
    this.raw.colliders = value;
  }

  get fixedRotation(): boolean {
    return this.raw.fixedRotation;
  }

  set fixedRotation(value: boolean) {
    this.raw.fixedRotation = value;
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

  get gravityScale(): number {
    return this.raw.gravityScale;
  }

  set gravityScale(value: number) {
    this.raw.gravityScale = value;
  }

  get index(): number {
    return this.raw.index;
  }

  set index(value: number) {
    this.raw.index = value;
  }

  get inertia(): number {
    return this.raw.inertia;
  }

  set inertia(value: number) {
    this.raw.inertia = value;
  }

  get inverseInertia(): number {
    return this.raw.inverseInertia;
  }

  set inverseInertia(value: number) {
    this.raw.inverseInertia = value;
  }

  get inverseMass(): number {
    return this.raw.inverseMass;
  }

  set inverseMass(value: number) {
    this.raw.inverseMass = value;
  }

  get linearDamping(): number {
    return this.raw.linearDamping;
  }

  set linearDamping(value: number) {
    this.raw.linearDamping = value;
  }

  get mass(): number {
    return this.raw.mass;
  }

  set mass(value: number) {
    this.raw.mass = value;
  }

  get sleepEnabled(): boolean {
    return this.raw.sleepEnabled;
  }

  set sleepEnabled(value: boolean) {
    this.raw.sleepEnabled = value;
  }

  get sleeping(): boolean {
    return this.raw.sleeping;
  }

  set sleeping(value: boolean) {
    this.raw.sleeping = value;
  }

  get sleepTimer(): number {
    return this.raw.sleepTimer;
  }

  set sleepTimer(value: number) {
    this.raw.sleepTimer = value;
  }

  get torque(): number {
    return this.raw.torque;
  }

  set torque(value: number) {
    this.raw.torque = value;
  }

  get type(): Physics2DBodyType {
    return this.raw.type;
  }

  set type(value: Physics2DBodyType) {
    this.raw.type = value;
  }

  get velocityX(): number {
    return this.raw.velocityX;
  }

  set velocityX(value: number) {
    this.raw.velocityX = value;
  }

  get velocityY(): number {
    return this.raw.velocityY;
  }

  set velocityY(value: number) {
    this.raw.velocityY = value;
  }

  get x(): number {
    return this.raw.x;
  }

  set x(value: number) {
    this.raw.x = value;
  }

  get y(): number {
    return this.raw.y;
  }

  set y(value: number) {
    this.raw.y = value;
  }

  /** Whether a constraint between these two bodies still has anything to solve.
   *
   *  A constraint is live only while at least one of its ends can still move this step. Two sleeping
   *  bodies, a sleeper against static scenery, or two static bodies all resolve to nothing: every impulse
   *  the solver could compute would be applied to a body that is not being integrated.
   *
   *  Skipping is not merely an optimisation, and this is the reason sleep needs a solver-side test at all
   *  rather than only an integrator-side one. A resting contact usually carries penetration beyond the
   *  slop, so its positional bias is non-zero; solved, it hands the sleeping pair a velocity, which the
   *  end-of-step stillness test then reads as motion and wakes them again. A stack would twitch itself
   *  awake every step and never rest. */
  isPairAwake(b: RigidBody2D | Readonly<RigidBody2DRaw>): boolean {
    return isRigidBody2DPairAwake(this.raw, b instanceof Entity ? b.raw : b);
  }

  updateMassData(): void {
    updateRigidBody2DMassData(this.raw);
  }
}
