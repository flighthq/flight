import type { CollisionBuiltInShape3D } from '@flighthq/collision/contract';
import type {
  Physics3DAbi as Physics3DAbiRaw,
  Physics3DAbiBodyBuffer as Physics3DAbiBodyBufferRaw,
  Physics3DAbiCommandBuffer as Physics3DAbiCommandBufferRaw,
  Physics3DAbiContactBuffer as Physics3DAbiContactBufferRaw,
  Physics3DAbiContactHooks,
  Physics3DAbiContactSelection,
  Physics3DAbiExecutionResult as Physics3DAbiExecutionResultRaw,
  Physics3DAbiJointBuffer as Physics3DAbiJointBufferRaw,
  Physics3DAbiQueryBuffer as Physics3DAbiQueryBufferRaw,
  Physics3DAbiStepStatus,
  Physics3DAbiWorldHandle,
  Physics3DAbiWorldStatus,
} from '@flighthq/physics3d-abi/contract';
import {
  createPhysics3DAbi,
  createPhysics3DAbiWorld,
  createReferencePhysics3DAbi,
  destroyPhysics3DAbiWorld,
  executePhysics3DAbiCommands,
  getPhysics3DAbiWorldStatus,
  queryPhysics3DAbiPoint,
  queryPhysics3DAbiRay,
  queryPhysics3DAbiRayClosest,
  queryPhysics3DAbiRegion,
  queryPhysics3DAbiShapeCast,
  readPhysics3DAbiBodies,
  readPhysics3DAbiContacts,
  readPhysics3DAbiJoints,
  stepPhysics3DAbiWorld,
} from '@flighthq/physics3d-abi/contract';
import type { Physics3DQueryFilter as Physics3DQueryFilterRaw } from '@flighthq/physics3d/contract';
import type { SpatialAabb3D } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DAbiBodyBuffer } from './physics3DAbiBodyBuffer.ts';
import type { Physics3DAbiCommandBuffer } from './physics3DAbiCommandBuffer.ts';
import type { Physics3DAbiContactBuffer } from './physics3DAbiContactBuffer.ts';
import type { Physics3DAbiExecutionResult } from './physics3DAbiExecutionResult.ts';
import type { Physics3DAbiJointBuffer } from './physics3DAbiJointBuffer.ts';
import type { Physics3DAbiQueryBuffer } from './physics3DAbiQueryBuffer.ts';
import type { Physics3DQueryFilter } from './physics3DQueryFilter.ts';

export class Physics3DAbi extends Entity {
  declare readonly raw: Physics3DAbiRaw;

  constructor(raw: Physics3DAbiRaw = createPhysics3DAbi()) {
    super(raw);
  }

  static create(): Physics3DAbi {
    return new Physics3DAbi(createPhysics3DAbi());
  }

  static createReference(): Physics3DAbi {
    return Physics3DAbi.from(createReferencePhysics3DAbi());
  }

  static override from(raw: Physics3DAbiRaw): Physics3DAbi {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbi(raw);
    if (wrapper instanceof Physics3DAbi) return wrapper;
    throw new TypeError('Cannot create Physics3DAbi: the entity already has a different wrapper');
  }

  get capabilities(): number {
    return this.raw.capabilities;
  }

  get createWorld(): Physics3DAbiRaw['createWorld'] {
    return this.raw.createWorld;
  }

  get destroyWorld(): Physics3DAbiRaw['destroyWorld'] {
    return this.raw.destroyWorld;
  }

  get execute(): Physics3DAbiRaw['execute'] {
    return this.raw.execute;
  }

  get getWorldStatus(): Physics3DAbiRaw['getWorldStatus'] {
    return this.raw.getWorldStatus;
  }

  get queryPoint(): Physics3DAbiRaw['queryPoint'] {
    return this.raw.queryPoint;
  }

  get queryRay(): Physics3DAbiRaw['queryRay'] {
    return this.raw.queryRay;
  }

  get queryRegion(): Physics3DAbiRaw['queryRegion'] {
    return this.raw.queryRegion;
  }

  get queryShapeCast(): Physics3DAbiRaw['queryShapeCast'] {
    return this.raw.queryShapeCast;
  }

  get readBodies(): Physics3DAbiRaw['readBodies'] {
    return this.raw.readBodies;
  }

  get readContacts(): Physics3DAbiRaw['readContacts'] {
    return this.raw.readContacts;
  }

  get readJoints(): Physics3DAbiRaw['readJoints'] {
    return this.raw.readJoints;
  }

  get step(): Physics3DAbiRaw['step'] {
    return this.raw.step;
  }

  get version(): number {
    return this.raw.version;
  }

  createPhysics3DAbiWorld(): Physics3DAbiWorldHandle {
    return createPhysics3DAbiWorld(this.raw);
  }

  destroyPhysics3DAbiWorld(world: Physics3DAbiWorldHandle): boolean {
    return destroyPhysics3DAbiWorld(this.raw, world);
  }

  executeCommands(
    world: Physics3DAbiWorldHandle,
    commands: Physics3DAbiCommandBuffer | Readonly<Physics3DAbiCommandBufferRaw>,
    out: Physics3DAbiExecutionResult | Physics3DAbiExecutionResultRaw,
  ): boolean {
    return executePhysics3DAbiCommands(
      this.raw,
      world,
      commands instanceof Entity ? commands.raw : commands,
      out instanceof Entity ? out.raw : out,
    );
  }

  getPhysics3DAbiWorldStatus(world: Physics3DAbiWorldHandle): Physics3DAbiWorldStatus {
    return getPhysics3DAbiWorldStatus(this.raw, world);
  }

  queryPhysics3DAbiPoint(
    world: Physics3DAbiWorldHandle,
    x: number,
    y: number,
    z: number,
    out: Physics3DAbiQueryBuffer | Physics3DAbiQueryBufferRaw,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics3DAbiPoint(
      this.raw,
      world,
      x,
      y,
      z,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics3DAbiRay(
    world: Physics3DAbiWorldHandle,
    originX: number,
    originY: number,
    originZ: number,
    directionX: number,
    directionY: number,
    directionZ: number,
    out: Physics3DAbiQueryBuffer | Physics3DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics3DAbiRay(
      this.raw,
      world,
      originX,
      originY,
      originZ,
      directionX,
      directionY,
      directionZ,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics3DAbiRegion(
    world: Physics3DAbiWorldHandle,
    region: Readonly<SpatialAabb3D>,
    out: Physics3DAbiQueryBuffer | Physics3DAbiQueryBufferRaw,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics3DAbiRegion(
      this.raw,
      world,
      region,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics3DAbiShapeCast(
    world: Physics3DAbiWorldHandle,
    shape: Readonly<CollisionBuiltInShape3D>,
    dx: number,
    dy: number,
    dz: number,
    out: Physics3DAbiQueryBuffer | Physics3DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics3DAbiShapeCast(
      this.raw,
      world,
      shape,
      dx,
      dy,
      dz,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRayClosest(
    world: Physics3DAbiWorldHandle,
    originX: number,
    originY: number,
    originZ: number,
    directionX: number,
    directionY: number,
    directionZ: number,
    out: Physics3DAbiQueryBuffer | Physics3DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics3DQueryFilter | Readonly<Physics3DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics3DAbiRayClosest(
      this.raw,
      world,
      originX,
      originY,
      originZ,
      directionX,
      directionY,
      directionZ,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  readPhysics3DAbiBodies(
    world: Physics3DAbiWorldHandle,
    bodyIds: Readonly<Uint32Array<ArrayBufferLike>> | null,
    out: Physics3DAbiBodyBuffer | Physics3DAbiBodyBufferRaw,
  ): boolean {
    return readPhysics3DAbiBodies(this.raw, world, bodyIds, out instanceof Entity ? out.raw : out);
  }

  readPhysics3DAbiContacts(
    world: Physics3DAbiWorldHandle,
    selection: Physics3DAbiContactSelection,
    out: Physics3DAbiContactBuffer | Physics3DAbiContactBufferRaw,
  ): boolean {
    return readPhysics3DAbiContacts(this.raw, world, selection, out instanceof Entity ? out.raw : out);
  }

  readPhysics3DAbiJoints(
    world: Physics3DAbiWorldHandle,
    out: Physics3DAbiJointBuffer | Physics3DAbiJointBufferRaw,
  ): boolean {
    return readPhysics3DAbiJoints(this.raw, world, out instanceof Entity ? out.raw : out);
  }

  stepWorld(
    world: Physics3DAbiWorldHandle,
    dt: number,
    hooks?: Readonly<Physics3DAbiContactHooks> | null,
  ): Physics3DAbiStepStatus {
    return stepPhysics3DAbiWorld(this.raw, world, dt, hooks);
  }
}
