import type { Physics3DRayHit, Physics3DRayResult as Physics3DRayResultRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DRayResult } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DRayResult extends Entity {
  declare readonly raw: Physics3DRayResultRaw;

  constructor(raw: Physics3DRayResultRaw = createPhysics3DRayResult()) {
    super(raw);
  }

  static create(): Physics3DRayResult {
    return new Physics3DRayResult(createPhysics3DRayResult());
  }

  static override from(raw: Physics3DRayResultRaw): Physics3DRayResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DRayResult(raw);
    if (wrapper instanceof Physics3DRayResult) return wrapper;
    throw new TypeError('Cannot create Physics3DRayResult: the entity already has a different wrapper');
  }

  get hitCount(): number {
    return this.raw.hitCount;
  }

  set hitCount(value: number) {
    this.raw.hitCount = value;
  }

  get hits(): Physics3DRayHit[] {
    return this.raw.hits;
  }

  set hits(value: Physics3DRayHit[]) {
    this.raw.hits = value;
  }
}
