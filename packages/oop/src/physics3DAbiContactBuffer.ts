import type { Physics3DAbiContactBuffer as Physics3DAbiContactBufferRaw } from '@flighthq/physics3d-abi/contract';
import { createPhysics3DAbiContactBuffer } from '@flighthq/physics3d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics3DAbiContactBuffer extends Entity {
  declare readonly raw: Physics3DAbiContactBufferRaw;

  constructor(raw: Physics3DAbiContactBufferRaw) {
    super(raw);
  }

  static create(contactCapacity: number, pointCapacity: number): Physics3DAbiContactBuffer {
    return new Physics3DAbiContactBuffer(createPhysics3DAbiContactBuffer(contactCapacity, pointCapacity));
  }

  static override from(raw: Physics3DAbiContactBufferRaw): Physics3DAbiContactBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics3DAbiContactBuffer(raw);
    if (wrapper instanceof Physics3DAbiContactBuffer) return wrapper;
    throw new TypeError('Cannot create Physics3DAbiContactBuffer: the entity already has a different wrapper');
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

  get pointCount(): number {
    return this.raw.pointCount;
  }

  set pointCount(value: number) {
    this.raw.pointCount = value;
  }

  get pointCounts(): Uint32Array<ArrayBufferLike> {
    return this.raw.pointCounts;
  }

  get pointFeatureIds(): Uint32Array<ArrayBufferLike> {
    return this.raw.pointFeatureIds;
  }

  get pointStarts(): Uint32Array<ArrayBufferLike> {
    return this.raw.pointStarts;
  }

  get pointValues(): Float64Array<ArrayBufferLike> {
    return this.raw.pointValues;
  }

  get requiredCount(): number {
    return this.raw.requiredCount;
  }

  set requiredCount(value: number) {
    this.raw.requiredCount = value;
  }

  get requiredPointCount(): number {
    return this.raw.requiredPointCount;
  }

  set requiredPointCount(value: number) {
    this.raw.requiredPointCount = value;
  }

  get values(): Float64Array<ArrayBufferLike> {
    return this.raw.values;
  }
}
