import type { Physics2DQueryFilter as Physics2DQueryFilterRaw } from '@flighthq/physics2d/contract';
import { createPhysics2DQueryFilter } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DQueryFilter extends Entity {
  declare readonly raw: Physics2DQueryFilterRaw;

  constructor(raw: Physics2DQueryFilterRaw = createPhysics2DQueryFilter()) {
    super(raw);
  }

  static create(): Physics2DQueryFilter {
    return new Physics2DQueryFilter(createPhysics2DQueryFilter());
  }

  static override from(raw: Physics2DQueryFilterRaw): Physics2DQueryFilter {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DQueryFilter(raw);
    if (wrapper instanceof Physics2DQueryFilter) return wrapper;
    throw new TypeError('Cannot create Physics2DQueryFilter: the entity already has a different wrapper');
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
