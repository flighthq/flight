import type {
  Physics3DContact as Physics3DContactRaw,
  Physics3DContactPoint as Physics3DContactPointRaw,
} from '@flighthq/physics3d/contract';
import { createPhysics3DContact, isPhysics3DContactValid } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DContact extends Entity {
  declare readonly raw: Physics3DContactRaw;

  constructor(raw: Physics3DContactRaw) {
    super(raw);
  }

  static create(bodyA: number, bodyB: number, colliderA?: number, colliderB?: number): Physics3DContact {
    return new Physics3DContact(createPhysics3DContact(bodyA, bodyB, colliderA, colliderB));
  }

  static override from(raw: Physics3DContactRaw): Physics3DContact {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DContact(raw);
    if (wrapper instanceof Physics3DContact) return wrapper;
    throw new TypeError('Cannot create Physics3DContact: the entity already has a different wrapper');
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

  get colliderA(): number {
    return this.raw.colliderA;
  }

  set colliderA(value: number) {
    this.raw.colliderA = value;
  }

  get colliderB(): number {
    return this.raw.colliderB;
  }

  set colliderB(value: number) {
    this.raw.colliderB = value;
  }

  get enabled(): boolean {
    return this.raw.enabled;
  }

  set enabled(value: boolean) {
    this.raw.enabled = value;
  }

  get friction(): number {
    return this.raw.friction;
  }

  set friction(value: number) {
    this.raw.friction = value;
  }

  get normalX(): number {
    return this.raw.normalX;
  }

  set normalX(value: number) {
    this.raw.normalX = value;
  }

  get normalY(): number {
    return this.raw.normalY;
  }

  set normalY(value: number) {
    this.raw.normalY = value;
  }

  get normalZ(): number {
    return this.raw.normalZ;
  }

  set normalZ(value: number) {
    this.raw.normalZ = value;
  }

  get pointCount(): number {
    return this.raw.pointCount;
  }

  set pointCount(value: number) {
    this.raw.pointCount = value;
  }

  get points(): Physics3DContactPointRaw[] {
    return this.raw.points;
  }

  set points(value: Physics3DContactPointRaw[]) {
    this.raw.points = value;
  }

  get restitution(): number {
    return this.raw.restitution;
  }

  set restitution(value: number) {
    this.raw.restitution = value;
  }

  get sensor(): boolean {
    return this.raw.sensor;
  }

  set sensor(value: boolean) {
    this.raw.sensor = value;
  }

  get touching(): boolean {
    return this.raw.touching;
  }

  set touching(value: boolean) {
    this.raw.touching = value;
  }

  isValid(): boolean {
    return isPhysics3DContactValid(this.raw);
  }
}
