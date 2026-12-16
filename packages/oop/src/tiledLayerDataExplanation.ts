import type {
  TiledLayerDataExplanation as TiledLayerDataExplanationRaw,
  TiledLayerDataFailure,
} from '@flighthq/tilemap-formats/contract';
import {
  getTiledLayerDataExplanationPreservedAsZeroGrid,
  getTiledLayerDataExplanationReason,
} from '@flighthq/tilemap-formats/contract';

import { Entity, getEntityWrapperAs } from './entity.ts';

export class TiledLayerDataExplanation extends Entity {
  declare readonly raw: TiledLayerDataExplanationRaw;

  constructor(raw: TiledLayerDataExplanationRaw) {
    super(raw);
  }

  static override from(raw: TiledLayerDataExplanationRaw): TiledLayerDataExplanation {
    const wrapper = getEntityWrapperAs<Entity>(raw);
    if (wrapper === null) return new TiledLayerDataExplanation(raw);
    if (wrapper instanceof TiledLayerDataExplanation) return wrapper;
    throw new TypeError('Cannot create TiledLayerDataExplanation: the entity already has a different wrapper');
  }

  get preservedAsZeroGrid(): boolean {
    return this.raw.preservedAsZeroGrid;
  }

  set preservedAsZeroGrid(value: boolean) {
    this.raw.preservedAsZeroGrid = value;
  }

  get reason(): TiledLayerDataFailure | 'decoded' {
    return this.raw.reason;
  }

  set reason(value: TiledLayerDataFailure | 'decoded') {
    this.raw.reason = value;
  }

  /** Return whether the layer data was preserved as a zero grid. */
  getPreservedAsZeroGrid(): boolean {
    return getTiledLayerDataExplanationPreservedAsZeroGrid(this.raw);
  }

  /** Return the reason recorded in the layer data explanation. */
  getReason(): TiledLayerDataExplanationRaw['reason'] {
    return getTiledLayerDataExplanationReason(this.raw);
  }
}
