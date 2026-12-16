import type { MeshTriangleVertexIndices as MeshTriangleVertexIndicesRaw } from '@flighthq/meshgeometry/contract';
import { createMeshTriangleVertexIndices } from '@flighthq/meshgeometry/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class MeshTriangleVertexIndices extends Entity {
  declare readonly raw: MeshTriangleVertexIndicesRaw;

  constructor(raw: MeshTriangleVertexIndicesRaw) {
    super(raw);
  }

  static create(i0: number, i1: number, i2: number): MeshTriangleVertexIndices {
    return new MeshTriangleVertexIndices(createMeshTriangleVertexIndices(i0, i1, i2));
  }

  static override from(raw: MeshTriangleVertexIndicesRaw): MeshTriangleVertexIndices {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new MeshTriangleVertexIndices(raw);
    if (wrapper instanceof MeshTriangleVertexIndices) return wrapper;
    throw new TypeError('Cannot create MeshTriangleVertexIndices: the entity already has a different wrapper');
  }

  get i0(): number {
    return this.raw.i0;
  }

  set i0(value: number) {
    this.raw.i0 = value;
  }

  get i1(): number {
    return this.raw.i1;
  }

  set i1(value: number) {
    this.raw.i1 = value;
  }

  get i2(): number {
    return this.raw.i2;
  }

  set i2(value: number) {
    this.raw.i2 = value;
  }
}
