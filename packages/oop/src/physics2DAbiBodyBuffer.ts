import type { Physics2DAbiBodyBuffer as Physics2DAbiBodyBufferRaw } from '@flighthq/physics2d-abi/contract';
import { createPhysics2DAbiBodyBuffer } from '@flighthq/physics2d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DAbiBodyBuffer extends Entity {
  declare readonly raw: Physics2DAbiBodyBufferRaw;

  constructor(raw: Physics2DAbiBodyBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics2DAbiBodyBuffer {
    return new Physics2DAbiBodyBuffer(createPhysics2DAbiBodyBuffer(capacity));
  }

  static override from(raw: Physics2DAbiBodyBufferRaw): Physics2DAbiBodyBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiBodyBuffer(raw);
    if (wrapper instanceof Physics2DAbiBodyBuffer) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiBodyBuffer: the entity already has a different wrapper');
  }

  get count(): number {
    return this.raw.count;
  }

  set count(value: number) {
    this.raw.count = value;
  }

  get flags(): Uint32Array<ArrayBufferLike> {
    return this.raw.flags;
  }

  get ids(): Uint32Array<ArrayBufferLike> {
    return this.raw.ids;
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
