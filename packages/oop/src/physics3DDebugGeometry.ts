import type {
  Physics3DDebugGeometry as Physics3DDebugGeometryRaw,
  Physics3DDebugGeometryOptions,
  Physics3DDebugLine,
  Physics3DDebugSphere,
  Physics3DWorld as Physics3DWorldRaw,
} from '@flighthq/physics3d/contract';
import { createPhysics3DDebugGeometry, writePhysics3DDebugGeometry } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics3DWorld } from './physics3DWorld.ts';

export class Physics3DDebugGeometry extends Entity {
  declare readonly raw: Physics3DDebugGeometryRaw;

  constructor(raw: Physics3DDebugGeometryRaw = createPhysics3DDebugGeometry()) {
    super(raw);
  }

  static create(): Physics3DDebugGeometry {
    return new Physics3DDebugGeometry(createPhysics3DDebugGeometry());
  }

  static override from(raw: Physics3DDebugGeometryRaw): Physics3DDebugGeometry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DDebugGeometry(raw);
    if (wrapper instanceof Physics3DDebugGeometry) return wrapper;
    throw new TypeError('Cannot create Physics3DDebugGeometry: the entity already has a different wrapper');
  }

  get lineCount(): number {
    return this.raw.lineCount;
  }

  set lineCount(value: number) {
    this.raw.lineCount = value;
  }

  get lines(): Physics3DDebugLine[] {
    return this.raw.lines;
  }

  set lines(value: Physics3DDebugLine[]) {
    this.raw.lines = value;
  }

  get sphereCount(): number {
    return this.raw.sphereCount;
  }

  set sphereCount(value: number) {
    this.raw.sphereCount = value;
  }

  get spheres(): Physics3DDebugSphere[] {
    return this.raw.spheres;
  }

  set spheres(value: Physics3DDebugSphere[]) {
    this.raw.spheres = value;
  }

  write(
    world: Physics3DWorld | Readonly<Physics3DWorldRaw>,
    options?: Readonly<Partial<Physics3DDebugGeometryOptions>>,
  ): void {
    writePhysics3DDebugGeometry(world instanceof Entity ? world.raw : world, this.raw, options);
  }
}
