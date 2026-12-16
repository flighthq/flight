import type { Physics3DAbiQueryBuffer as Physics3DAbiQueryBufferRaw } from '@flighthq/physics3d-abi/contract';
import { createPhysics3DAbiQueryBuffer } from '@flighthq/physics3d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DAbiQueryBuffer extends Entity {
  declare readonly raw: Physics3DAbiQueryBufferRaw;

  constructor(raw: Physics3DAbiQueryBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics3DAbiQueryBuffer {
    return new Physics3DAbiQueryBuffer(createPhysics3DAbiQueryBuffer(capacity));
  }

  static override from(raw: Physics3DAbiQueryBufferRaw): Physics3DAbiQueryBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiQueryBuffer(raw);
    if (wrapper instanceof Physics3DAbiQueryBuffer) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiQueryBuffer: the entity already has a different wrapper');
  }

  get bodyIds(): Uint32Array<ArrayBufferLike> {
    return this.raw.bodyIds;
  }

  get colliderIds(): Uint32Array<ArrayBufferLike> {
    return this.raw.colliderIds;
  }

  get count(): number {
    return this.raw.count;
  }

  set count(value: number) {
    this.raw.count = value;
  }

  get requiredCount(): number {
    return this.raw.requiredCount;
  }

  set requiredCount(value: number) {
    this.raw.requiredCount = value;
  }

  get values(): Float64Array<ArrayBufferLike> {
    return this.raw.values;
  }
}
