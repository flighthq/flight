import type { Physics2DAbiContactBuffer as Physics2DAbiContactBufferRaw } from '@flighthq/physics2d-abi/contract';
import { createPhysics2DAbiContactBuffer } from '@flighthq/physics2d-abi/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class Physics2DAbiContactBuffer extends Entity {
  declare readonly raw: Physics2DAbiContactBufferRaw;

  constructor(raw: Physics2DAbiContactBufferRaw) {
    super(raw);
  }

  static create(contactCapacity: number, pointCapacity: number): Physics2DAbiContactBuffer {
    return new Physics2DAbiContactBuffer(createPhysics2DAbiContactBuffer(contactCapacity, pointCapacity));
  }

  static override from(raw: Physics2DAbiContactBufferRaw): Physics2DAbiContactBuffer {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new Physics2DAbiContactBuffer(raw);
    if (wrapper instanceof Physics2DAbiContactBuffer) return wrapper;
    throw new TypeError('Cannot create Physics2DAbiContactBuffer: the entity already has a different wrapper');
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
