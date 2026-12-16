import type { Physics2DContact as Physics2DContactRaw, Physics2DContactPoint } from '@flighthq/physics2d/contract';
import { isPhysics2DContactValid } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DContact extends Entity {
  declare readonly raw: Physics2DContactRaw;

  constructor(raw: Physics2DContactRaw) {
    super(raw);
  }

  static override from(raw: Physics2DContactRaw): Physics2DContact {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DContact(raw);
    if (wrapper instanceof Physics2DContact) return wrapper;
    throw new TypeError('Cannot create Physics2DContact: the entity already has a different wrapper');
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

  get pointCount(): number {
    return this.raw.pointCount;
  }

  set pointCount(value: number) {
    this.raw.pointCount = value;
  }

  get points(): Physics2DContactPoint[] {
    return this.raw.points;
  }

  set points(value: Physics2DContactPoint[]) {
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
    return isPhysics2DContactValid(this.raw);
  }
}
