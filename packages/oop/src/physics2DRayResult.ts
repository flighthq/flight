import type { Physics2DRayHit, Physics2DRayResult as Physics2DRayResultRaw } from '@flighthq/physics2d/contract';
import { createPhysics2DRayResult } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DRayResult extends Entity {
  declare readonly raw: Physics2DRayResultRaw;

  constructor(raw: Physics2DRayResultRaw = createPhysics2DRayResult()) {
    super(raw);
  }

  static create(): Physics2DRayResult {
    return new Physics2DRayResult(createPhysics2DRayResult());
  }

  static override from(raw: Physics2DRayResultRaw): Physics2DRayResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DRayResult(raw);
    if (wrapper instanceof Physics2DRayResult) return wrapper;
    throw new TypeError('Cannot create Physics2DRayResult: the entity already has a different wrapper');
  }

  get hitCount(): number {
    return this.raw.hitCount;
  }

  set hitCount(value: number) {
    this.raw.hitCount = value;
  }

  get hits(): Physics2DRayHit[] {
    return this.raw.hits;
  }

  set hits(value: Physics2DRayHit[]) {
    this.raw.hits = value;
  }
}
