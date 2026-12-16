import type { CollisionBuiltInShape2D } from '@flighthq/collision/contract';
import type {
  Physics2DAbi as Physics2DAbiRaw,
  Physics2DAbiBodyBuffer as Physics2DAbiBodyBufferRaw,
  Physics2DAbiCommandBuffer as Physics2DAbiCommandBufferRaw,
  Physics2DAbiContactBuffer as Physics2DAbiContactBufferRaw,
  Physics2DAbiContactHooks,
  Physics2DAbiContactSelection,
  Physics2DAbiExecutionResult as Physics2DAbiExecutionResultRaw,
  Physics2DAbiJointBuffer as Physics2DAbiJointBufferRaw,
  Physics2DAbiQueryBuffer as Physics2DAbiQueryBufferRaw,
  Physics2DAbiStepStatus,
  Physics2DAbiWorldHandle,
  Physics2DAbiWorldStatus,
} from '@flighthq/physics2d-abi/contract';
import {
  createPhysics2DAbi,
  createPhysics2DAbiWorld,
  createReferencePhysics2DAbi,
  destroyPhysics2DAbiWorld,
  executePhysics2DAbiCommands,
  getPhysics2DAbiWorldStatus,
  queryPhysics2DAbiPoint,
  queryPhysics2DAbiRay,
  queryPhysics2DAbiRayClosest,
  queryPhysics2DAbiRegion,
  queryPhysics2DAbiShapeCast,
  readPhysics2DAbiBodies,
  readPhysics2DAbiContacts,
  readPhysics2DAbiJoints,
  stepPhysics2DAbiWorld,
} from '@flighthq/physics2d-abi/contract';
import type { Physics2DQueryFilter as Physics2DQueryFilterRaw } from '@flighthq/physics2d/contract';
import type { SpatialAabb2D } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DAbiBodyBuffer } from './physics2DAbiBodyBuffer.ts';
import type { Physics2DAbiCommandBuffer } from './physics2DAbiCommandBuffer.ts';
import type { Physics2DAbiContactBuffer } from './physics2DAbiContactBuffer.ts';
import type { Physics2DAbiExecutionResult } from './physics2DAbiExecutionResult.ts';
import type { Physics2DAbiJointBuffer } from './physics2DAbiJointBuffer.ts';
import type { Physics2DAbiQueryBuffer } from './physics2DAbiQueryBuffer.ts';
import type { Physics2DQueryFilter } from './physics2DQueryFilter.ts';

export class Physics2DAbi extends Entity {
  declare readonly raw: Physics2DAbiRaw;

  constructor(raw: Physics2DAbiRaw = createPhysics2DAbi()) {
    super(raw);
  }

  static create(): Physics2DAbi {
    return new Physics2DAbi(createPhysics2DAbi());
  }

  static createReference(): Physics2DAbi {
    return Physics2DAbi.from(createReferencePhysics2DAbi());
  }

  static override from(raw: Physics2DAbiRaw): Physics2DAbi {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbi(raw);
    if (wrapper instanceof Physics2DAbi) return wrapper;
    throw new TypeError('Cannot create Physics2DAbi: the entity already has a different wrapper');
  }

  get capabilities(): number {
    return this.raw.capabilities;
  }

  get createWorld(): Physics2DAbiRaw['createWorld'] {
    return this.raw.createWorld;
  }

  get destroyWorld(): Physics2DAbiRaw['destroyWorld'] {
    return this.raw.destroyWorld;
  }

  get execute(): Physics2DAbiRaw['execute'] {
    return this.raw.execute;
  }

  get getWorldStatus(): Physics2DAbiRaw['getWorldStatus'] {
    return this.raw.getWorldStatus;
  }

  get queryPoint(): Physics2DAbiRaw['queryPoint'] {
    return this.raw.queryPoint;
  }

  get queryRay(): Physics2DAbiRaw['queryRay'] {
    return this.raw.queryRay;
  }

  get queryRegion(): Physics2DAbiRaw['queryRegion'] {
    return this.raw.queryRegion;
  }

  get queryShapeCast(): Physics2DAbiRaw['queryShapeCast'] {
    return this.raw.queryShapeCast;
  }

  get readBodies(): Physics2DAbiRaw['readBodies'] {
    return this.raw.readBodies;
  }

  get readContacts(): Physics2DAbiRaw['readContacts'] {
    return this.raw.readContacts;
  }

  get readJoints(): Physics2DAbiRaw['readJoints'] {
    return this.raw.readJoints;
  }

  get step(): Physics2DAbiRaw['step'] {
    return this.raw.step;
  }

  get version(): number {
    return this.raw.version;
  }

  createPhysics2DAbiWorld(): Physics2DAbiWorldHandle {
    return createPhysics2DAbiWorld(this.raw);
  }

  destroyPhysics2DAbiWorld(world: Physics2DAbiWorldHandle): boolean {
    return destroyPhysics2DAbiWorld(this.raw, world);
  }

  executeCommands(
    world: Physics2DAbiWorldHandle,
    commands: Physics2DAbiCommandBuffer | Readonly<Physics2DAbiCommandBufferRaw>,
    out: Physics2DAbiExecutionResult | Physics2DAbiExecutionResultRaw,
  ): boolean {
    return executePhysics2DAbiCommands(
      this.raw,
      world,
      commands instanceof Entity ? commands.raw : commands,
      out instanceof Entity ? out.raw : out,
    );
  }

  getPhysics2DAbiWorldStatus(world: Physics2DAbiWorldHandle): Physics2DAbiWorldStatus {
    return getPhysics2DAbiWorldStatus(this.raw, world);
  }

  queryPhysics2DAbiPoint(
    world: Physics2DAbiWorldHandle,
    x: number,
    y: number,
    out: Physics2DAbiQueryBuffer | Physics2DAbiQueryBufferRaw,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics2DAbiPoint(
      this.raw,
      world,
      x,
      y,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics2DAbiRay(
    world: Physics2DAbiWorldHandle,
    originX: number,
    originY: number,
    directionX: number,
    directionY: number,
    out: Physics2DAbiQueryBuffer | Physics2DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics2DAbiRay(
      this.raw,
      world,
      originX,
      originY,
      directionX,
      directionY,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics2DAbiRegion(
    world: Physics2DAbiWorldHandle,
    region: Readonly<SpatialAabb2D>,
    out: Physics2DAbiQueryBuffer | Physics2DAbiQueryBufferRaw,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics2DAbiRegion(
      this.raw,
      world,
      region,
      out instanceof Entity ? out.raw : out,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryPhysics2DAbiShapeCast(
    world: Physics2DAbiWorldHandle,
    shape: Readonly<CollisionBuiltInShape2D>,
    dx: number,
    dy: number,
    out: Physics2DAbiQueryBuffer | Physics2DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics2DAbiShapeCast(
      this.raw,
      world,
      shape,
      dx,
      dy,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  queryRayClosest(
    world: Physics2DAbiWorldHandle,
    originX: number,
    originY: number,
    directionX: number,
    directionY: number,
    out: Physics2DAbiQueryBuffer | Physics2DAbiQueryBufferRaw,
    maxFraction?: number,
    filter?: Physics2DQueryFilter | Readonly<Physics2DQueryFilterRaw> | null,
  ): boolean {
    return queryPhysics2DAbiRayClosest(
      this.raw,
      world,
      originX,
      originY,
      directionX,
      directionY,
      out instanceof Entity ? out.raw : out,
      maxFraction,
      filter instanceof Entity ? filter.raw : filter,
    );
  }

  readPhysics2DAbiBodies(
    world: Physics2DAbiWorldHandle,
    bodyIds: Readonly<Uint32Array<ArrayBufferLike>> | null,
    out: Physics2DAbiBodyBuffer | Physics2DAbiBodyBufferRaw,
  ): boolean {
    return readPhysics2DAbiBodies(this.raw, world, bodyIds, out instanceof Entity ? out.raw : out);
  }

  readPhysics2DAbiContacts(
    world: Physics2DAbiWorldHandle,
    selection: Physics2DAbiContactSelection,
    out: Physics2DAbiContactBuffer | Physics2DAbiContactBufferRaw,
  ): boolean {
    return readPhysics2DAbiContacts(this.raw, world, selection, out instanceof Entity ? out.raw : out);
  }

  readPhysics2DAbiJoints(
    world: Physics2DAbiWorldHandle,
    out: Physics2DAbiJointBuffer | Physics2DAbiJointBufferRaw,
  ): boolean {
    return readPhysics2DAbiJoints(this.raw, world, out instanceof Entity ? out.raw : out);
  }

  stepWorld(
    world: Physics2DAbiWorldHandle,
    dt: number,
    hooks?: Readonly<Physics2DAbiContactHooks> | null,
  ): Physics2DAbiStepStatus {
    return stepPhysics2DAbiWorld(this.raw, world, dt, hooks);
  }
}
