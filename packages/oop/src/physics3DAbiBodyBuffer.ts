import type { Physics3DAbiBodyBuffer as Physics3DAbiBodyBufferRaw } from '@flighthq/physics3d-abi/contract';
import { createPhysics3DAbiBodyBuffer } from '@flighthq/physics3d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DAbiBodyBuffer extends Entity {
  declare readonly raw: Physics3DAbiBodyBufferRaw;

  constructor(raw: Physics3DAbiBodyBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics3DAbiBodyBuffer {
    return new Physics3DAbiBodyBuffer(createPhysics3DAbiBodyBuffer(capacity));
  }

  static override from(raw: Physics3DAbiBodyBufferRaw): Physics3DAbiBodyBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiBodyBuffer(raw);
    if (wrapper instanceof Physics3DAbiBodyBuffer) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiBodyBuffer: the entity already has a different wrapper');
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
