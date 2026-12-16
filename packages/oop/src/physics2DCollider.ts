import type { CollisionBuiltInShape2D } from '@flighthq/collision/contract';
import type {
  Physics2DCollider as Physics2DColliderRaw,
  Physics2DCollisionFilter,
  Physics2DMassData,
  Physics2DMaterial,
  Physics2DWorld as Physics2DWorldRaw,
  RigidBody2D as RigidBody2DRaw,
} from '@flighthq/physics2d/contract';
import {
  addPhysics2DCollider,
  computePhysics2DColliderMassData,
  createPhysics2DCollider,
  invalidatePhysics2DCollider,
  removePhysics2DCollider,
  updatePhysics2DColliderWorldShape,
  writePhysics2DColliderBounds,
} from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DWorld } from './physics2DWorld.ts';
import type { RigidBody2D } from './rigidBody2D.ts';

export class Physics2DCollider extends Entity {
  declare readonly raw: Physics2DColliderRaw;

  constructor(raw: Physics2DColliderRaw) {
    super(raw);
  }

  static create(
    local: CollisionBuiltInShape2D,
    material: Physics2DMaterial,
    sensor?: boolean,
    filter?: Readonly<Physics2DCollisionFilter>,
  ): Physics2DCollider {
    return new Physics2DCollider(createPhysics2DCollider(local, material, sensor, filter));
  }

  static override from(raw: Physics2DColliderRaw): Physics2DCollider {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DCollider(raw);
    if (wrapper instanceof Physics2DCollider) return wrapper;
    throw new TypeError('Cannot create Physics2DCollider: the entity already has a different wrapper');
  }

  get filter(): Physics2DCollisionFilter {
    return this.raw.filter;
  }

  set filter(value: Physics2DCollisionFilter) {
    this.raw.filter = value;
  }

  get local(): CollisionBuiltInShape2D {
    return this.raw.local;
  }

  set local(value: CollisionBuiltInShape2D) {
    this.raw.local = value;
  }

  get material(): Physics2DMaterial {
    return this.raw.material;
  }

  set material(value: Physics2DMaterial) {
    this.raw.material = value;
  }

  get sensor(): boolean {
    return this.raw.sensor;
  }

  set sensor(value: boolean) {
    this.raw.sensor = value;
  }

  get world(): CollisionBuiltInShape2D {
    return this.raw.world;
  }

  set world(value: CollisionBuiltInShape2D) {
    this.raw.world = value;
  }

  add(world: Physics2DWorld | Physics2DWorldRaw, body: RigidBody2D | RigidBody2DRaw): void {
    addPhysics2DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  computeMassData(out: Physics2DMassData): void {
    computePhysics2DColliderMassData(this.raw, out);
  }

  invalidate(world: Physics2DWorld | Physics2DWorldRaw, body: RigidBody2D | RigidBody2DRaw): boolean {
    return invalidatePhysics2DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  remove(world: Physics2DWorld | Physics2DWorldRaw, body: RigidBody2D | RigidBody2DRaw): boolean {
    return removePhysics2DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  updateWorldShape(body: RigidBody2D | Readonly<RigidBody2DRaw>): void {
    updatePhysics2DColliderWorldShape(this.raw, body instanceof Entity ? body.raw : body);
  }

  writeBounds(out: { minX: number; minY: number; maxX: number; maxY: number }): void {
    writePhysics2DColliderBounds(this.raw, out);
  }
}
