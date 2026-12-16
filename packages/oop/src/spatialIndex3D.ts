import type {
  SpatialAabb3D,
  SpatialFrustum3D,
  SpatialIndex3D as SpatialIndex3DRaw,
  SpatialIndexBackend3D,
  SpatialIndexRuntime3D,
  SpatialIndexingExplanation,
  SpatialObjectId,
  SpatialPair,
} from '@flighthq/spatial/contract';
import {
  clearSpatialIndex3D,
  createSpatialIndex3D,
  explainSpatialIndexing3D,
  insertSpatialObject3D,
  querySpatialFrustum3D,
  querySpatialPairs3D,
  querySpatialPoint3D,
  querySpatialRay3D,
  querySpatialRegion3D,
  querySpatialSphere3D,
  removeSpatialObject3D,
  updateSpatialObject3D,
} from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpatialIndex3D extends Entity {
  declare readonly raw: SpatialIndex3DRaw;

  constructor(raw: SpatialIndex3DRaw = createSpatialIndex3D()) {
    super(raw);
  }

  static create(backend?: SpatialIndexBackend3D): SpatialIndex3D {
    return new SpatialIndex3D(createSpatialIndex3D(backend));
  }

  static override from(raw: SpatialIndex3DRaw): SpatialIndex3D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpatialIndex3D(raw);
    if (wrapper instanceof SpatialIndex3D) return wrapper;
    throw new TypeError('Cannot create SpatialIndex3D: the entity already has a different wrapper');
  }

  get runtime(): SpatialIndexRuntime3D {
    return this.raw.runtime;
  }

  set runtime(value: SpatialIndexRuntime3D) {
    this.raw.runtime = value;
  }

  clear(): void {
    clearSpatialIndex3D(this.raw);
  }

  explainIndexing3D(id: SpatialObjectId): SpatialIndexingExplanation {
    return explainSpatialIndexing3D(this.raw, id);
  }

  insertObject3D(id: SpatialObjectId, bounds: Readonly<SpatialAabb3D>): boolean {
    return insertSpatialObject3D(this.raw, id, bounds);
  }

  queryFrustum3D(frustum: Readonly<SpatialFrustum3D>, out: SpatialObjectId[], slices?: number): void {
    querySpatialFrustum3D(this.raw, frustum, out, slices);
  }

  queryPairs3D(out: SpatialPair[]): void {
    querySpatialPairs3D(this.raw, out);
  }

  queryPoint3D(x: number, y: number, z: number, out: SpatialObjectId[]): void {
    querySpatialPoint3D(this.raw, x, y, z, out);
  }

  queryRay3D(x: number, y: number, z: number, dx: number, dy: number, dz: number, out: SpatialObjectId[]): void {
    querySpatialRay3D(this.raw, x, y, z, dx, dy, dz, out);
  }

  queryRegion3D(region: Readonly<SpatialAabb3D>, out: SpatialObjectId[]): void {
    querySpatialRegion3D(this.raw, region, out);
  }

  querySphere3D(x: number, y: number, z: number, radius: number, out: SpatialObjectId[]): void {
    querySpatialSphere3D(this.raw, x, y, z, radius, out);
  }

  removeObject3D(id: SpatialObjectId): void {
    removeSpatialObject3D(this.raw, id);
  }

  updateObject3D(id: SpatialObjectId, bounds: Readonly<SpatialAabb3D>): boolean {
    return updateSpatialObject3D(this.raw, id, bounds);
  }
}
