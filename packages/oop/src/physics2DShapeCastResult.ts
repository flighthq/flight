import type {
  Physics2DCollider as Physics2DColliderRaw,
  Physics2DShapeCastResult as Physics2DShapeCastResultRaw,
  RigidBody2D as RigidBody2DRaw,
} from '@flighthq/physics2d/contract';
import { createPhysics2DShapeCastResult } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Physics2DCollider } from './physics2DCollider.ts';
import { RigidBody2D } from './rigidBody2D.ts';

export class Physics2DShapeCastResult extends Entity {
  declare readonly raw: Physics2DShapeCastResultRaw;

  constructor(raw: Physics2DShapeCastResultRaw = createPhysics2DShapeCastResult()) {
    super(raw);
  }

  static create(): Physics2DShapeCastResult {
    return new Physics2DShapeCastResult(createPhysics2DShapeCastResult());
  }

  static override from(raw: Physics2DShapeCastResultRaw): Physics2DShapeCastResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DShapeCastResult(raw);
    if (wrapper instanceof Physics2DShapeCastResult) return wrapper;
    throw new TypeError('Cannot create Physics2DShapeCastResult: the entity already has a different wrapper');
  }

  get body(): RigidBody2D | null {
    const raw = this.raw.body;
    return raw === null || raw === undefined ? raw : RigidBody2D.from(raw);
  }

  set body(value: RigidBody2D | RigidBody2DRaw | null) {
    this.raw.body = value instanceof Entity ? value.raw : value;
  }

  get collider(): Physics2DCollider | null {
    const raw = this.raw.collider;
    return raw === null || raw === undefined ? raw : Physics2DCollider.from(raw);
  }

  set collider(value: Physics2DCollider | Physics2DColliderRaw | null) {
    this.raw.collider = value instanceof Entity ? value.raw : value;
  }

  get colliderIndex(): number {
    return this.raw.colliderIndex;
  }

  set colliderIndex(value: number) {
    this.raw.colliderIndex = value;
  }

  get fraction(): number {
    return this.raw.fraction;
  }

  set fraction(value: number) {
    this.raw.fraction = value;
  }

  get hit(): boolean {
    return this.raw.hit;
  }

  set hit(value: boolean) {
    this.raw.hit = value;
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
}
