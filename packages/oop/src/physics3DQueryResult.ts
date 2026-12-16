import type { Physics3DQueryHit, Physics3DQueryResult as Physics3DQueryResultRaw } from '@flighthq/physics3d/contract';
import { createPhysics3DQueryResult } from '@flighthq/physics3d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DQueryResult extends Entity {
  declare readonly raw: Physics3DQueryResultRaw;

  constructor(raw: Physics3DQueryResultRaw = createPhysics3DQueryResult()) {
    super(raw);
  }

  static create(): Physics3DQueryResult {
    return new Physics3DQueryResult(createPhysics3DQueryResult());
  }

  static override from(raw: Physics3DQueryResultRaw): Physics3DQueryResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DQueryResult(raw);
    if (wrapper instanceof Physics3DQueryResult) return wrapper;
    throw new TypeError('Cannot create Physics3DQueryResult: the entity already has a different wrapper');
  }

  get hitCount(): number {
    return this.raw.hitCount;
  }

  set hitCount(value: number) {
    this.raw.hitCount = value;
  }

  get hits(): Physics3DQueryHit[] {
    return this.raw.hits;
  }

  set hits(value: Physics3DQueryHit[]) {
    this.raw.hits = value;
  }
}
