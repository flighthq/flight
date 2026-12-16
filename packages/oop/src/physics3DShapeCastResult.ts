import type {
  Physics3DCollider as Physics3DColliderRaw,
  Physics3DShapeCastResult as Physics3DShapeCastResultRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';
import { createPhysics3DShapeCastResult } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import { Physics3DCollider } from './physics3DCollider.ts';
import { RigidBody3D } from './rigidBody3D.ts';

export class Physics3DShapeCastResult extends Entity {
  declare readonly raw: Physics3DShapeCastResultRaw;

  constructor(raw: Physics3DShapeCastResultRaw = createPhysics3DShapeCastResult()) {
    super(raw);
  }

  static create(): Physics3DShapeCastResult {
    return new Physics3DShapeCastResult(createPhysics3DShapeCastResult());
  }

  static override from(raw: Physics3DShapeCastResultRaw): Physics3DShapeCastResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DShapeCastResult(raw);
    if (wrapper instanceof Physics3DShapeCastResult) return wrapper;
    throw new TypeError('Cannot create Physics3DShapeCastResult: the entity already has a different wrapper');
  }

  get body(): RigidBody3D | null {
    const raw = this.raw.body;
    return raw === null || raw === undefined ? raw : RigidBody3D.from(raw);
  }

  set body(value: RigidBody3D | RigidBody3DRaw | null) {
    this.raw.body = value instanceof Entity ? value.raw : value;
  }

  get collider(): Physics3DCollider | null {
    const raw = this.raw.collider;
    return raw === null || raw === undefined ? raw : Physics3DCollider.from(raw);
  }

  set collider(value: Physics3DCollider | Physics3DColliderRaw | null) {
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

  get normalZ(): number {
    return this.raw.normalZ;
  }

  set normalZ(value: number) {
    this.raw.normalZ = value;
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

  get z(): number {
    return this.raw.z;
  }

  set z(value: number) {
    this.raw.z = value;
  }
}
