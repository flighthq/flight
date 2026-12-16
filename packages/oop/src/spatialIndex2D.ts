import type {
  SpatialAabb2D,
  SpatialIndex2D as SpatialIndex2DRaw,
  SpatialIndexBackend2D,
  SpatialIndexRuntime2D,
  SpatialIndexingExplanation,
  SpatialObjectId,
  SpatialPair,
} from '@flighthq/spatial/contract';
import {
  clearSpatialIndex2D,
  createSpatialIndex2D,
  explainSpatialIndexing2D,
  insertSpatialObject2D,
  querySpatialPairs2D,
  querySpatialPoint2D,
  querySpatialRay2D,
  querySpatialRegion2D,
  removeSpatialObject2D,
  updateSpatialObject2D,
} from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpatialIndex2D extends Entity {
  declare readonly raw: SpatialIndex2DRaw;

  constructor(raw: SpatialIndex2DRaw = createSpatialIndex2D()) {
    super(raw);
  }

  static create(backend?: SpatialIndexBackend2D): SpatialIndex2D {
    return new SpatialIndex2D(createSpatialIndex2D(backend));
  }

  static override from(raw: SpatialIndex2DRaw): SpatialIndex2D {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpatialIndex2D(raw);
    if (wrapper instanceof SpatialIndex2D) return wrapper;
    throw new TypeError('Cannot create SpatialIndex2D: the entity already has a different wrapper');
  }

  get runtime(): SpatialIndexRuntime2D {
    return this.raw.runtime;
  }

  set runtime(value: SpatialIndexRuntime2D) {
    this.raw.runtime = value;
  }

  clear(): void {
    clearSpatialIndex2D(this.raw);
  }

  explainIndexing2D(id: SpatialObjectId): SpatialIndexingExplanation {
    return explainSpatialIndexing2D(this.raw, id);
  }

  insertObject2D(id: SpatialObjectId, bounds: Readonly<SpatialAabb2D>): boolean {
    return insertSpatialObject2D(this.raw, id, bounds);
  }

  queryPairs2D(out: SpatialPair[]): void {
    querySpatialPairs2D(this.raw, out);
  }

  queryPoint2D(x: number, y: number, out: SpatialObjectId[]): void {
    querySpatialPoint2D(this.raw, x, y, out);
  }

  queryRay2D(x: number, y: number, dx: number, dy: number, out: SpatialObjectId[]): void {
    querySpatialRay2D(this.raw, x, y, dx, dy, out);
  }

  queryRegion2D(region: Readonly<SpatialAabb2D>, out: SpatialObjectId[]): void {
    querySpatialRegion2D(this.raw, region, out);
  }

  removeObject2D(id: SpatialObjectId): void {
    removeSpatialObject2D(this.raw, id);
  }

  updateObject2D(id: SpatialObjectId, bounds: Readonly<SpatialAabb2D>): boolean {
    return updateSpatialObject2D(this.raw, id, bounds);
  }
}
