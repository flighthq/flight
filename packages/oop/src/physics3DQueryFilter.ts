import type { Physics3DQueryFilter as Physics3DQueryFilterRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DQueryFilter } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DQueryFilter extends Entity {
  declare readonly raw: Physics3DQueryFilterRaw;

  constructor(raw: Physics3DQueryFilterRaw = createPhysics3DQueryFilter()) {
    super(raw);
  }

  static create(): Physics3DQueryFilter {
    return new Physics3DQueryFilter(createPhysics3DQueryFilter());
  }

  static override from(raw: Physics3DQueryFilterRaw): Physics3DQueryFilter {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DQueryFilter(raw);
    if (wrapper instanceof Physics3DQueryFilter) return wrapper;
    throw new TypeError('Cannot create Physics3DQueryFilter: the entity already has a different wrapper');
  }

  get categoryBits(): number {
    return this.raw.categoryBits;
  }

  set categoryBits(value: number) {
    this.raw.categoryBits = value;
  }

  get includeDynamic(): boolean {
    return this.raw.includeDynamic;
  }

  set includeDynamic(value: boolean) {
    this.raw.includeDynamic = value;
  }

  get includeKinematic(): boolean {
    return this.raw.includeKinematic;
  }

  set includeKinematic(value: boolean) {
    this.raw.includeKinematic = value;
  }

  get includeSensors(): boolean {
    return this.raw.includeSensors;
  }

  set includeSensors(value: boolean) {
    this.raw.includeSensors = value;
  }

  get includeStatic(): boolean {
    return this.raw.includeStatic;
  }

  set includeStatic(value: boolean) {
    this.raw.includeStatic = value;
  }

  get maskBits(): number {
    return this.raw.maskBits;
  }

  set maskBits(value: number) {
    this.raw.maskBits = value;
  }
}
