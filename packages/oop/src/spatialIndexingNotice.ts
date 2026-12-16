import type {
  SpatialIndexingMode,
  SpatialIndexingNotice as SpatialIndexingNoticeRaw,
  SpatialIndexingOperation,
  SpatialIndexingReason,
  SpatialObjectId,
} from '@flighthq/spatial/contract';
import { formatSpatialIndexingNotice, reportSpatialIndexing } from '@flighthq/spatial/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class SpatialIndexingNotice extends Entity {
  declare readonly raw: SpatialIndexingNoticeRaw;

  constructor(raw: SpatialIndexingNoticeRaw) {
    super(raw);
  }

  static override from(raw: SpatialIndexingNoticeRaw): SpatialIndexingNotice {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new SpatialIndexingNotice(raw);
    if (wrapper instanceof SpatialIndexingNotice) return wrapper;
    throw new TypeError('Cannot create SpatialIndexingNotice: the entity already has a different wrapper');
  }

  get cellSize(): number {
    return this.raw.cellSize;
  }

  get id(): SpatialObjectId {
    return this.raw.id;
  }

  get mode(): SpatialIndexingMode {
    return this.raw.mode;
  }

  get operation(): SpatialIndexingOperation {
    return this.raw.operation;
  }

  get reason(): SpatialIndexingReason | null {
    return this.raw.reason;
  }

  get wouldOccupyBucketCount(): number {
    return this.raw.wouldOccupyBucketCount;
  }

  format(): string {
    return formatSpatialIndexingNotice(this.raw);
  }

  report(): void {
    reportSpatialIndexing(this.raw);
  }
}
