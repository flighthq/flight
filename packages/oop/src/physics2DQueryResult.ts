import type { Physics2DQueryHit, Physics2DQueryResult as Physics2DQueryResultRaw } from '@flighthq/physics2d/contract';
import { createPhysics2DQueryResult } from '@flighthq/physics2d/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DQueryResult extends Entity {
  declare readonly raw: Physics2DQueryResultRaw;

  constructor(raw: Physics2DQueryResultRaw = createPhysics2DQueryResult()) {
    super(raw);
  }

  static create(): Physics2DQueryResult {
    return new Physics2DQueryResult(createPhysics2DQueryResult());
  }

  static override from(raw: Physics2DQueryResultRaw): Physics2DQueryResult {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DQueryResult(raw);
    if (wrapper instanceof Physics2DQueryResult) return wrapper;
    throw new TypeError('Cannot create Physics2DQueryResult: the entity already has a different wrapper');
  }

  get hitCount(): number {
    return this.raw.hitCount;
  }

  set hitCount(value: number) {
    this.raw.hitCount = value;
  }

  get hits(): Physics2DQueryHit[] {
    return this.raw.hits;
  }

  set hits(value: Physics2DQueryHit[]) {
    this.raw.hits = value;
  }
}
