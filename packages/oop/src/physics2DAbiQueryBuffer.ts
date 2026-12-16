import type { Physics2DAbiQueryBuffer as Physics2DAbiQueryBufferRaw } from '@flighthq/physics2d-abi/contract';
import { createPhysics2DAbiQueryBuffer } from '@flighthq/physics2d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DAbiQueryBuffer extends Entity {
  declare readonly raw: Physics2DAbiQueryBufferRaw;

  constructor(raw: Physics2DAbiQueryBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics2DAbiQueryBuffer {
    return new Physics2DAbiQueryBuffer(createPhysics2DAbiQueryBuffer(capacity));
  }

  static override from(raw: Physics2DAbiQueryBufferRaw): Physics2DAbiQueryBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiQueryBuffer(raw);
    if (wrapper instanceof Physics2DAbiQueryBuffer) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiQueryBuffer: the entity already has a different wrapper');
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
