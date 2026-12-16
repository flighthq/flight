import type { CollisionColliderShape3D } from '@flighthq/collision/contract';
import type {
  Physics3DCollider as Physics3DColliderRaw,
  Physics3DCollisionFilter,
  Physics3DMassData as Physics3DMassDataRaw,
  Physics3DMaterial,
  Physics3DWorld as Physics3DWorldRaw,
  RigidBody3D as RigidBody3DRaw,
} from '@flighthq/physics3d/contract';
import {
  addPhysics3DCollider,
  computePhysics3DColliderMassData,
  createPhysics3DCollider,
  invalidatePhysics3DCollider,
  removePhysics3DCollider,
  updatePhysics3DColliderWorldShape,
  writePhysics3DColliderBounds,
} from '@flighthq/physics3d/contract';
import type { SpatialAabb3D } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DMassData } from './physics3DMassData.ts';
import type { Physics3DWorld } from './physics3DWorld.ts';
import type { RigidBody3D } from './rigidBody3D.ts';

export class Physics3DCollider extends Entity {
  declare readonly raw: Physics3DColliderRaw;

  constructor(raw: Physics3DColliderRaw) {
    super(raw);
  }

  static create(
    local: Readonly<CollisionColliderShape3D>,
    material?: Readonly<Physics3DMaterial>,
    filter?: Readonly<Physics3DCollisionFilter>,
    sensor?: boolean,
  ): Physics3DCollider {
    return new Physics3DCollider(createPhysics3DCollider(local, material, filter, sensor));
  }

  static override from(raw: Physics3DColliderRaw): Physics3DCollider {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DCollider(raw);
    if (wrapper instanceof Physics3DCollider) return wrapper;
    throw new TypeError('Cannot create Physics3DCollider: the entity already has a different wrapper');
  }

  get filter(): Physics3DCollisionFilter {
    return this.raw.filter;
  }

  set filter(value: Physics3DCollisionFilter) {
    this.raw.filter = value;
  }

  get local(): CollisionColliderShape3D {
    return this.raw.local;
  }

  set local(value: CollisionColliderShape3D) {
    this.raw.local = value;
  }

  get material(): Physics3DMaterial {
    return this.raw.material;
  }

  set material(value: Physics3DMaterial) {
    this.raw.material = value;
  }

  get sensor(): boolean {
    return this.raw.sensor;
  }

  set sensor(value: boolean) {
    this.raw.sensor = value;
  }

  get world(): CollisionColliderShape3D {
    return this.raw.world;
  }

  set world(value: CollisionColliderShape3D) {
    this.raw.world = value;
  }

  add(world: Physics3DWorld | Physics3DWorldRaw, body: RigidBody3D | RigidBody3DRaw): void {
    addPhysics3DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  computeMassData(out: Physics3DMassData | Physics3DMassDataRaw): void {
    computePhysics3DColliderMassData(this.raw, out instanceof Entity ? out.raw : out);
  }

  invalidate(world: Physics3DWorld | Physics3DWorldRaw, body: RigidBody3D | RigidBody3DRaw): boolean {
    return invalidatePhysics3DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  remove(world: Physics3DWorld | Physics3DWorldRaw, body: RigidBody3D | RigidBody3DRaw): boolean {
    return removePhysics3DCollider(
      world instanceof Entity ? world.raw : world,
      body instanceof Entity ? body.raw : body,
      this.raw,
    );
  }

  updateWorldShape(body: RigidBody3D | Readonly<RigidBody3DRaw>): void {
    updatePhysics3DColliderWorldShape(this.raw, body instanceof Entity ? body.raw : body);
  }

  writeBounds(out: SpatialAabb3D): void {
    writePhysics3DColliderBounds(this.raw, out);
  }
}
