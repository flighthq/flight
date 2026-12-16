import type {
  Physics2DDebugCircle,
  Physics2DDebugGeometry as Physics2DDebugGeometryRaw,
  Physics2DDebugGeometryOptions,
  Physics2DDebugLine,
  Physics2DWorld as Physics2DWorldRaw,
} from '@flighthq/physics2d/contract';
import { createPhysics2DDebugGeometry, writePhysics2DDebugGeometry } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';
import type { Physics2DWorld } from './physics2DWorld.ts';

export class Physics2DDebugGeometry extends Entity {
  declare readonly raw: Physics2DDebugGeometryRaw;

  constructor(raw: Physics2DDebugGeometryRaw = createPhysics2DDebugGeometry()) {
    super(raw);
  }

  static create(): Physics2DDebugGeometry {
    return new Physics2DDebugGeometry(createPhysics2DDebugGeometry());
  }

  static override from(raw: Physics2DDebugGeometryRaw): Physics2DDebugGeometry {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DDebugGeometry(raw);
    if (wrapper instanceof Physics2DDebugGeometry) return wrapper;
    throw new TypeError('Cannot create Physics2DDebugGeometry: the entity already has a different wrapper');
  }

  get circleCount(): number {
    return this.raw.circleCount;
  }

  set circleCount(value: number) {
    this.raw.circleCount = value;
  }

  get circles(): Physics2DDebugCircle[] {
    return this.raw.circles;
  }

  set circles(value: Physics2DDebugCircle[]) {
    this.raw.circles = value;
  }

  get lineCount(): number {
    return this.raw.lineCount;
  }

  set lineCount(value: number) {
    this.raw.lineCount = value;
  }

  get lines(): Physics2DDebugLine[] {
    return this.raw.lines;
  }

  set lines(value: Physics2DDebugLine[]) {
    this.raw.lines = value;
  }

  write(
    world: Physics2DWorld | Readonly<Physics2DWorldRaw>,
    options?: Readonly<Partial<Physics2DDebugGeometryOptions>>,
  ): void {
    writePhysics2DDebugGeometry(world instanceof Entity ? world.raw : world, this.raw, options);
  }
}
