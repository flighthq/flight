import type { Physics2DAbiJointBuffer as Physics2DAbiJointBufferRaw } from '@flighthq/physics2d-abi/contract';
import { createPhysics2DAbiJointBuffer } from '@flighthq/physics2d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DAbiJointBuffer extends Entity {
  declare readonly raw: Physics2DAbiJointBufferRaw;

  constructor(raw: Physics2DAbiJointBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics2DAbiJointBuffer {
    return new Physics2DAbiJointBuffer(createPhysics2DAbiJointBuffer(capacity));
  }

  static override from(raw: Physics2DAbiJointBufferRaw): Physics2DAbiJointBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiJointBuffer(raw);
    if (wrapper instanceof Physics2DAbiJointBuffer) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiJointBuffer: the entity already has a different wrapper');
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
