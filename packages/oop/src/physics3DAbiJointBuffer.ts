import type { Physics3DAbiJointBuffer as Physics3DAbiJointBufferRaw } from '@flighthq/physics3d-abi/contract';
import { createPhysics3DAbiJointBuffer } from '@flighthq/physics3d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DAbiJointBuffer extends Entity {
  declare readonly raw: Physics3DAbiJointBufferRaw;

  constructor(raw: Physics3DAbiJointBufferRaw) {
    super(raw);
  }

  static create(capacity: number): Physics3DAbiJointBuffer {
    return new Physics3DAbiJointBuffer(createPhysics3DAbiJointBuffer(capacity));
  }

  static override from(raw: Physics3DAbiJointBufferRaw): Physics3DAbiJointBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiJointBuffer(raw);
    if (wrapper instanceof Physics3DAbiJointBuffer) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiJointBuffer: the entity already has a different wrapper');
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
